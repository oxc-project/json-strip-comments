//! Scans JSON outside of comments 64 bytes at a time.
//!
//! Each block becomes a few bit masks, with one bit per byte. Strings and trailing commas are
//! then found with arithmetic on the masks, without a branch per string or per byte.

use std::arch::x86_64::{
    __m128i, __m256i, _mm_clmulepi64_si128, _mm_cmpeq_epi8, _mm_cvtsi64_si128, _mm_cvtsi128_si64,
    _mm_loadu_si128, _mm_min_epu8, _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8,
    _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_min_epu8, _mm256_movemask_epi8, _mm256_or_si256,
    _mm256_set1_epi8,
};

use crate::State::{self, InString, StringEscape, Top};

pub const SIZE: usize = 64;

/// Where [`scan`] stopped.
pub struct Stop {
    pub position: usize,
    pub state: State,
    /// A comma that only whitespace follows up to `position`.
    pub pending_comma: Option<usize>,
    /// The next bytes are for the byte by byte loop: there is a comment, and often more of them
    /// near it, or something that the scan can not handle.
    pub pause: bool,
}

/// A block in vectors, or the result of comparing each of its bytes: all bits set or none.
///
/// # Safety
///
/// The functions may only be called if the CPU has what the implementation is named after.
trait Block: Copy {
    unsafe fn load(bytes: &[u8; SIZE]) -> Self;
    unsafe fn splat(byte: u8) -> Self;
    unsafe fn equal(self, other: Self) -> Self;
    unsafe fn min(self, other: Self) -> Self;
    unsafe fn or(self, other: Self) -> Self;
    /// One bit per byte, the first byte in the lowest bit.
    unsafe fn mask(self) -> u64;
    /// Each bit becomes the parity of itself and all lower bits: set from an opening quote up to
    /// the byte before the closing one.
    unsafe fn prefix_xor(bits: u64) -> u64;
}

#[derive(Clone, Copy)]
struct Sse2([__m128i; 4]);

impl Sse2 {
    #[inline(always)]
    fn zip(self, other: Self, f: impl Fn(__m128i, __m128i) -> __m128i) -> Self {
        let ([a, b, c, d], [e, g, h, i]) = (self.0, other.0);
        Self([f(a, e), f(b, g), f(c, h), f(d, i)])
    }
}

impl Block for Sse2 {
    #[inline(always)]
    unsafe fn load(bytes: &[u8; SIZE]) -> Self {
        let pointer = bytes.as_ptr().cast::<__m128i>();
        // SAFETY: the four unaligned loads read the 64 bytes.
        unsafe {
            Self([
                _mm_loadu_si128(pointer),
                _mm_loadu_si128(pointer.add(1)),
                _mm_loadu_si128(pointer.add(2)),
                _mm_loadu_si128(pointer.add(3)),
            ])
        }
    }

    #[inline(always)]
    unsafe fn splat(byte: u8) -> Self {
        Self([splat(byte); 4])
    }

    #[inline(always)]
    unsafe fn equal(self, other: Self) -> Self {
        // SAFETY: SSE2 is part of x86_64.
        self.zip(other, |a, b| unsafe { _mm_cmpeq_epi8(a, b) })
    }

    #[inline(always)]
    unsafe fn min(self, other: Self) -> Self {
        // SAFETY: SSE2 is part of x86_64.
        self.zip(other, |a, b| unsafe { _mm_min_epu8(a, b) })
    }

    #[inline(always)]
    unsafe fn or(self, other: Self) -> Self {
        // SAFETY: SSE2 is part of x86_64.
        self.zip(other, |a, b| unsafe { _mm_or_si128(a, b) })
    }

    #[inline(always)]
    unsafe fn mask(self) -> u64 {
        // SAFETY: SSE2 is part of x86_64.
        let [a, b, c, d] = self.0.map(|bytes| unsafe { _mm_movemask_epi8(bytes) as u64 });
        a | b << 16 | c << 32 | d << 48
    }

    #[inline(always)]
    unsafe fn prefix_xor(mut bits: u64) -> u64 {
        bits ^= bits << 1;
        bits ^= bits << 2;
        bits ^= bits << 4;
        bits ^= bits << 8;
        bits ^= bits << 16;
        bits ^ (bits << 32)
    }
}

/// Also needs the carry-less multiplication, which all CPUs with AVX2 have.
#[derive(Clone, Copy)]
struct Avx2([__m256i; 2]);

// SAFETY: for each function here, the caller checks for AVX2 and PCLMULQDQ.
impl Block for Avx2 {
    #[inline(always)]
    unsafe fn load(bytes: &[u8; SIZE]) -> Self {
        let pointer = bytes.as_ptr().cast::<__m256i>();
        // SAFETY: the two unaligned loads read the 64 bytes.
        unsafe { Self([_mm256_loadu_si256(pointer), _mm256_loadu_si256(pointer.add(1))]) }
    }

    #[inline(always)]
    unsafe fn splat(byte: u8) -> Self {
        // SAFETY: see above.
        unsafe { Self([_mm256_set1_epi8(i8::from_ne_bytes([byte])); 2]) }
    }

    #[inline(always)]
    unsafe fn equal(self, other: Self) -> Self {
        let ([a, b], [c, d]) = (self.0, other.0);
        // SAFETY: see above.
        unsafe { Self([_mm256_cmpeq_epi8(a, c), _mm256_cmpeq_epi8(b, d)]) }
    }

    #[inline(always)]
    unsafe fn min(self, other: Self) -> Self {
        let ([a, b], [c, d]) = (self.0, other.0);
        // SAFETY: see above.
        unsafe { Self([_mm256_min_epu8(a, c), _mm256_min_epu8(b, d)]) }
    }

    #[inline(always)]
    unsafe fn or(self, other: Self) -> Self {
        let ([a, b], [c, d]) = (self.0, other.0);
        // SAFETY: see above.
        unsafe { Self([_mm256_or_si256(a, c), _mm256_or_si256(b, d)]) }
    }

    #[inline(always)]
    unsafe fn mask(self) -> u64 {
        let [a, b] = self.0;
        // SAFETY: see above.
        unsafe {
            u64::from(_mm256_movemask_epi8(a) as u32)
                | u64::from(_mm256_movemask_epi8(b) as u32) << 32
        }
    }

    #[inline(always)]
    unsafe fn prefix_xor(bits: u64) -> u64 {
        // Without carries, multiplying by all ones adds up all lower bits.
        // SAFETY: see above.
        unsafe {
            let product =
                _mm_clmulepi64_si128::<0>(_mm_cvtsi64_si128(bits as i64), _mm_set1_epi8(-1));
            _mm_cvtsi128_si64(product) as u64
        }
    }
}

#[inline]
fn splat(byte: u8) -> __m128i {
    // SAFETY: SSE2 is part of x86_64.
    unsafe { _mm_set1_epi8(i8::from_ne_bytes([byte])) }
}

#[inline]
fn equal(bytes: __m128i, byte: u8) -> __m128i {
    // SAFETY: SSE2 is part of x86_64.
    unsafe { _mm_cmpeq_epi8(bytes, splat(byte)) }
}

/// Loads the first 16 bytes, if there are as many.
#[inline]
fn load(bytes: &[u8]) -> Option<__m128i> {
    let bytes = bytes.first_chunk::<16>()?;
    // SAFETY: SSE2 is part of x86_64, and the unaligned load reads 16 bytes.
    Some(unsafe { _mm_loadu_si128(bytes.as_ptr().cast::<__m128i>()) })
}

/// The bits of two bytes in a vector.
#[inline]
fn either(bytes: __m128i, first: u8, second: u8) -> u32 {
    // SAFETY: SSE2 is part of x86_64.
    unsafe { _mm_movemask_epi8(_mm_or_si128(equal(bytes, first), equal(bytes, second))) as u32 }
}

/// Whether there is a comment before the first string.
#[inline]
fn starts_with_comment(bytes: __m128i) -> bool {
    let comment = either(bytes, b'/', b'#');
    comment != 0 && comment.trailing_zeros() < either(bytes, b'"', b'"').trailing_zeros()
}

/// The length of the string whose first byte after the quote is the first of `bytes`, if it is
/// less than 16 and the string has no escapes.
#[inline]
pub fn short_string(bytes: &[u8]) -> Option<usize> {
    let length = either(load(bytes)?, b'"', b'\\').trailing_zeros() as usize;
    (length < 16 && bytes[length] == b'"').then_some(length)
}

/// The bytes after an odd number of backslashes, and whether the byte after the block is one.
/// The block must not start with an escaped byte.
#[inline]
fn escaped(backslash: u64) -> (u64, bool) {
    const ODD: u64 = 0xAAAA_AAAA_AAAA_AAAA;
    // From simdjson: subtracting finds the end of each run of backslashes, and whether that is at
    // an odd or an even position tells whether the run has an odd length.
    let maybe_escaped = backslash << 1;
    let escape_and_terminal = ((maybe_escaped | ODD).wrapping_sub(backslash)) ^ ODD;
    (escape_and_terminal ^ backslash, (escape_and_terminal & backslash) >> 63 != 0)
}

/// Scans from `start`, which must be outside of strings and comments, and blanks out trailing
/// commas. Stops at a comment, at the end, or at a block it can not handle.
// Not inlined, as it would take registers from the byte by byte loop.
#[inline(never)]
pub fn scan(buf: &mut [u8], start: usize, pending_comma: Option<usize>) -> Stop {
    // Scanning a block is not worth it for the few bytes before a comment.
    if load(&buf[start..]).is_some_and(starts_with_comment) {
        return Stop { position: start, state: Top, pending_comma, pause: true };
    }
    scan_with_features(buf, start, pending_comma)
}

// Not inlined, so that `scan` has nothing to save when it returns early.
#[inline(never)]
fn scan_with_features(buf: &mut [u8], start: usize, pending_comma: Option<usize>) -> Stop {
    let mut stop = if is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("pclmulqdq")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
    {
        // SAFETY: the CPU has all of them.
        unsafe { scan_avx2(buf, start, pending_comma) }
    } else {
        // SAFETY: SSE2 is part of x86_64.
        unsafe { scan_blocks::<Sse2>(buf, start, pending_comma) }
    };
    // The blocks take control characters for whitespace.
    if stop.pending_comma.is_some_and(|comma| !is_whitespace(&buf[comma + 1..stop.position])) {
        stop.pending_comma = None;
    }
    stop
}

fn is_whitespace(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_whitespace)
}

/// # Safety
///
/// The CPU must have the features named here.
#[target_feature(enable = "avx2,pclmulqdq,bmi1,bmi2")]
unsafe fn scan_avx2(buf: &mut [u8], start: usize, pending_comma: Option<usize>) -> Stop {
    // SAFETY: the caller checked for the features.
    unsafe { scan_blocks::<Avx2>(buf, start, pending_comma) }
}

/// # Safety
///
/// See [`Block`].
// Always inlined, so that it is compiled for the features of its caller.
#[inline(always)]
unsafe fn scan_blocks<B: Block>(
    buf: &mut [u8],
    start: usize,
    mut pending_comma: Option<usize>,
) -> Stop {
    // SAFETY: for all of these, the caller checked that the CPU has what `B` needs.
    let load = |bytes: &[u8; SIZE]| unsafe { B::load(bytes) };
    let equal = |block: B, byte: u8| unsafe { block.equal(B::splat(byte)) };
    let or = |a: B, b: B| unsafe { a.or(b) };
    let mask = |block: B| unsafe { block.mask() };
    // Spaces and all control characters, which is cheaper to find than only whitespace.
    let equal_or_less = |block: B, byte: u8| unsafe { block.min(B::splat(byte)).equal(block) };
    let prefix_xor = |bits: u64| unsafe { B::prefix_xor(bits) };
    let splat = |byte: u8| unsafe { B::splat(byte) };

    let mut i = start;
    // All bits are set if the block starts in a string.
    let mut in_string = 0u64;
    loop {
        let state = if in_string == 0 { Top } else { InString };
        let rest = &buf[i..];
        if rest.is_empty() {
            return Stop { position: i, state, pending_comma, pause: false };
        }
        let block = if let Some(bytes) = rest.first_chunk::<SIZE>() {
            load(bytes)
        } else {
            let mut bytes = [b' '; SIZE];
            bytes[..rest.len()].copy_from_slice(rest);
            load(&bytes)
        };
        let end = (i + SIZE).min(buf.len());

        let mut quote = mask(equal(block, b'"'));
        let mut ends_in_escape = false;
        let backslash = mask(equal(block, b'\\'));
        if backslash != 0 {
            let (escaped, carry) = escaped(backslash);
            quote &= !escaped;
            ends_in_escape = carry || (end - i < SIZE && escaped >> (end - i) & 1 != 0);
        }
        let strings = prefix_xor(quote) ^ in_string;

        let comment = mask(or(equal(block, b'/'), equal(block, b'#'))) & !strings;
        // The bytes before the first comment.
        let before = (comment & comment.wrapping_neg()).wrapping_sub(1);
        let outside = !strings & before;
        let comma = mask(equal(block, b',')) & outside;
        let blank = (mask(equal_or_less(block, b' ')) & outside) | !before;

        // Adding the byte after each comma to the blank bytes carries over the run of them
        // there, to the next other byte.
        let after_comma = (comma << 1) | u64::from(pending_comma.is_some());
        let (sum, carry) = after_comma.overflowing_add(blank);
        let next = sum & !blank;

        // Outside of strings a backslash escapes nothing, and of two commas in a row the second
        // one is not a trailing comma.
        if backslash & outside != 0 || next & comma != 0 {
            return Stop { position: i, state, pending_comma, pause: true };
        }

        // Most often the next byte is the quote of a key.
        if next & !quote != 0 {
            // Setting the bit of a space turns `]` into `}`, and nothing else.
            let mut trailing = next & mask(equal(or(block, splat(b' ')), b'}'));
            while trailing != 0 {
                let bracket = trailing.trailing_zeros() as usize;
                let position = match (comma & ((1 << bracket) - 1)).checked_ilog2() {
                    Some(bit) => Some(i + bit as usize),
                    None => pending_comma,
                };
                if let Some(position) = position {
                    if is_whitespace(&buf[position + 1..i + bracket]) {
                        buf[position] = b' ';
                    }
                }
                trailing &= trailing - 1;
            }
        }

        if !carry && comma >> 63 == 0 {
            pending_comma = None;
        } else if let Some(bit) = comma.checked_ilog2() {
            pending_comma = Some(i + bit as usize);
        }

        if comment != 0 {
            let position = i + comment.trailing_zeros() as usize;
            return Stop { position, state: Top, pending_comma, pause: true };
        }
        i = end;
        if ends_in_escape {
            return Stop { position: i, state: StringEscape, pending_comma, pause: false };
        }
        if strings == u64::MAX && quote == 0 {
            // Much of a long string is left more often than not.
            i = memchr::memchr2(b'"', b'\\', &buf[i..]).map_or(buf.len(), |offset| i + offset);
        }
        in_string = if strings >> 63 == 0 { 0 } else { u64::MAX };
    }
}
