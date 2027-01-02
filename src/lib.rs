//! Replace json comments and trailing commas in place.
//!
//! A fork of a fork:
//!
//! * <https://github.com/tmccombs/json-comments-rs>
//! * <https://github.com/parcel-bundler/parcel/pull/9032>
//!
//! `json-strip-comments` is a library to strip out comments from JSON. By processing text
//! through a [`StripComments`] adapter first, it is possible to use a standard JSON parser (such
//! as [serde_json](https://crates.io/crates/serde_json) with quasi-json input that contains
//! comments.
//!
//! In fact, this code makes few assumptions about the input and could probably be used to strip
//! comments out of other types of code as well, provided that strings use double quotes and
//! backslashes are used for escapes in strings.
//!
//! The following types of comments are supported:
//!   - C style block comments (`/* ... */`)
//!   - C style line comments (`// ...`)
//!   - Shell style line comments (`# ...`)
//!
//! ## Example
//!
//! ```rust
#![doc = include_str!("../examples/example.rs")]
//! ```

use std::io::{ErrorKind, Read, Result};

#[cfg(target_arch = "x86_64")]
mod block;

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
#[repr(u8)]
enum State {
    Top,
    /// Like [`Top`], where a scan of whole blocks is worth a try. Only used within [`strip_buf`].
    #[cfg(target_arch = "x86_64")]
    TopScan,
    InString,
    StringEscape,
    InComment,
    InBlockComment,
    MaybeCommentEnd,
    InLineComment,
}

#[cfg(target_arch = "x86_64")]
use State::TopScan;
use State::{
    InBlockComment, InComment, InLineComment, InString, MaybeCommentEnd, StringEscape, Top,
};

/// A [`Read`] that transforms another [`Read`] so that it changes all comments to spaces so that a downstream json parser
/// (such as json-serde) doesn't choke on them.
///
/// The supported comments are:
///   - C style block comments (`/* ... */`)
///   - C style line comments (`// ...`)
///   - Shell style line comments (`# ...`)
///
/// ## Example
/// ```
/// use json_strip_comments::StripComments;
/// use std::io::Read;
///
/// let input = r#"{
/// // c line comment
/// "a": "comment in string /* a */",
/// ## shell line comment
/// } /** end */"#;
///
/// let mut stripped = String::new();
/// StripComments::new(input.as_bytes()).read_to_string(&mut stripped).unwrap();
///
/// assert_eq!(stripped, "{
///                  \n\"a\": \"comment in string /* a */\",
///                     \n}           ");
///
/// ```
///
pub struct StripComments<T: Read> {
    inner: T,
    state: State,
}

impl<T> StripComments<T>
where
    T: Read,
{
    pub fn new(input: T) -> Self {
        Self { inner: input, state: Top }
    }
}

impl<T> Read for StripComments<T>
where
    T: Read,
{
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let count = self.inner.read(buf)?;
        if count > 0 {
            strip_buf(&mut self.state, &mut buf[..count])?;
        } else if self.state != Top && self.state != InLineComment {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(count)
    }
}

/// Strips comments and trailing commas from a string in place, replacing them with whitespace.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidData`] if a `/` is not followed by `/` or `*`.
///
/// ## Example
/// ```
/// use json_strip_comments::strip_comments_in_place;
///
/// let mut string = String::from(r#"{
/// // c line comment
/// "a": "comment in string /* a */"
/// ## shell line comment
/// } /** end */"#);
///
/// strip_comments_in_place(&mut string).unwrap();
///
/// assert_eq!(string, "{
///                  \n\"a\": \"comment in string /* a */\"
///                     \n}           ");
///
/// ```
#[inline]
pub fn strip_comments_in_place(s: &mut str) -> Result<()> {
    // SAFETY: only ASCII bytes are ever replaced, and they are replaced with ASCII spaces.
    // A UTF-8 multi-byte sequence never contains ASCII bytes, so the result is valid UTF-8.
    strip_buf(&mut Top, unsafe { s.as_bytes_mut() })
}

/// Alias of [`strip_comments_in_place`].
///
/// # Errors
///
/// See [`strip_comments_in_place`].
#[inline]
pub fn strip(s: &mut str) -> Result<()> {
    strip_comments_in_place(s)
}

/// Strips comments and trailing commas from a byte slice in place, replacing them with whitespace.
///
/// # Errors
///
/// See [`strip_comments_in_place`].
#[inline]
pub fn strip_slice(s: &mut [u8]) -> Result<()> {
    strip_buf(&mut Top, s)
}

/// Flag in [`BYTES`]: ends a run of [`Top`] state bytes.
const SPECIAL: u8 = 1;
/// Flag in [`BYTES`]: the same bytes as [`u8::is_ascii_whitespace`]. Looking them up keeps the
/// compiler from merging the loop that skips them with the `match` after it, which is slower.
const WHITESPACE: u8 = 2;

/// The flags of each byte. A short input has to load all it uses into the cache first: with one
/// table for both flags, aligned to the cache lines, that is two lines for all of ASCII.
#[repr(align(64))]
struct Bytes([u8; 256]);

static BYTES: Bytes = {
    let mut table = [0; 256];
    table[b'"' as usize] = SPECIAL;
    table[b'/' as usize] = SPECIAL;
    table[b'#' as usize] = SPECIAL;
    table[b',' as usize] = SPECIAL;
    table[b' ' as usize] = WHITESPACE;
    table[b'\t' as usize] = WHITESPACE;
    table[b'\n' as usize] = WHITESPACE;
    table[b'\x0C' as usize] = WHITESPACE;
    table[b'\r' as usize] = WHITESPACE;
    Bytes(table)
};

/// Whether a comment starts within 16 bytes, before any string or comma. Scanning a block is not
/// worth it for the few bytes before it.
#[cfg(target_arch = "x86_64")]
#[inline]
fn is_near_comment(buf: &[u8], mut i: usize) -> bool {
    let end = buf.len().min(i + 16);
    while i < end && BYTES.0[buf[i] as usize] & SPECIAL == 0 {
        i += 1;
    }
    matches!(buf.get(i), Some(b'/' | b'#'))
}

fn strip_buf(state: &mut State, buf: &mut [u8]) -> Result<()> {
    let len = buf.len();
    let mut i = 0;
    let mut s = *state;
    // Position of a comma that is followed only by whitespace and comments so far.
    // It is blanked out if the next significant byte is `}` or `]`.
    let mut pending_comma: Option<usize> = None;
    // The bytes before this position are not for the block scan. After a comment there often is
    // another one, and the scan is only faster if it gets past a whole block.
    #[cfg(target_arch = "x86_64")]
    let mut scan_from = 0;

    #[cfg(target_arch = "x86_64")]
    if s == Top {
        s = TopScan;
    }

    while i < len {
        match s {
            #[cfg(target_arch = "x86_64")]
            TopScan if is_near_comment(buf, i) => {
                s = Top;
                scan_from = i + block::SIZE;
            }
            #[cfg(target_arch = "x86_64")]
            TopScan => {
                let stop = block::scan(buf, i, pending_comma);
                i = stop.position;
                s = stop.state;
                pending_comma = stop.pending_comma;
                if stop.pause {
                    scan_from = i + block::SIZE;
                }
            }
            Top => {
                if let Some(comma) = pending_comma {
                    while i < len && BYTES.0[buf[i] as usize] & WHITESPACE != 0 {
                        i += 1;
                    }
                    if i == len {
                        break;
                    }
                    match buf[i] {
                        b'}' | b']' => {
                            buf[comma] = b' ';
                            pending_comma = None;
                        }
                        // A comment may sit between the comma and the closing bracket.
                        b'/' | b'#' => {}
                        // A comma right after a pending comma is not tracked itself,
                        // so `[1,,]` is left unchanged (same as previous versions).
                        b',' => {
                            pending_comma = None;
                            i += 1;
                            continue;
                        }
                        _ => pending_comma = None,
                    }
                }
                while i < len && BYTES.0[buf[i] as usize] & SPECIAL == 0 {
                    i += 1;
                }
                if i == len {
                    break;
                }
                match buf[i] {
                    b'"' => {
                        s = InString;
                        // Most strings are shorter than what it takes to call `memchr2`.
                        #[cfg(target_arch = "x86_64")]
                        if let Some(end) = block::short_string_end(buf, i) {
                            i = end;
                            s = Top;
                        }
                    }
                    b'/' => {
                        buf[i] = b' ';
                        s = InComment;
                        if let Some(next @ (b'/' | b'*')) = buf.get(i + 1).copied() {
                            i += 1;
                            buf[i] = b' ';
                            s = if next == b'/' { InLineComment } else { InBlockComment };
                        }
                    }
                    b'#' => {
                        buf[i] = b' ';
                        s = InLineComment;
                    }
                    _ => {
                        pending_comma = Some(i);
                        #[cfg(target_arch = "x86_64")]
                        if i >= scan_from {
                            s = TopScan;
                        }
                    }
                }
                i += 1;
            }
            InString => match memchr::memchr2(b'"', b'\\', &buf[i..]) {
                Some(offset) => {
                    i += offset;
                    s = if buf[i] == b'"' { Top } else { StringEscape };
                    i += 1;
                }
                None => i = len,
            },
            StringEscape => {
                s = InString;
                i += 1;
            }
            InComment => {
                s = match buf[i] {
                    b'*' => InBlockComment,
                    b'/' => InLineComment,
                    _ => {
                        *state = s;
                        return Err(ErrorKind::InvalidData.into());
                    }
                };
                buf[i] = b' ';
                i += 1;
            }
            InBlockComment => {
                // Look for the slash of the end: many comments have a `*` in each line.
                let start = i;
                s = loop {
                    match memchr::memchr(b'/', &buf[i..]) {
                        Some(offset) => {
                            i += offset + 1;
                            if offset > 0 && buf[i - 2] == b'*' {
                                break Top;
                            }
                            // Do not start a search for each slash of a line of them.
                            while i < len && buf[i] == b'/' {
                                i += 1;
                            }
                        }
                        None => {
                            let ends_in_star = i < len && buf[len - 1] == b'*';
                            i = len;
                            break if ends_in_star { MaybeCommentEnd } else { InBlockComment };
                        }
                    }
                };
                buf[start..i].fill(b' ');
                #[cfg(target_arch = "x86_64")]
                {
                    scan_from = i + block::SIZE;
                }
            }
            MaybeCommentEnd => {
                s = match buf[i] {
                    b'/' => {
                        #[cfg(target_arch = "x86_64")]
                        {
                            scan_from = i + block::SIZE;
                        }
                        Top
                    }
                    b'*' => MaybeCommentEnd,
                    _ => InBlockComment,
                };
                buf[i] = b' ';
                i += 1;
            }
            InLineComment => match memchr::memchr(b'\n', &buf[i..]) {
                Some(offset) => {
                    let end = i + offset;
                    buf[i..end].fill(b' ');
                    // The newline itself is kept and handled in `Top`.
                    i = end;
                    s = Top;
                    #[cfg(target_arch = "x86_64")]
                    {
                        scan_from = i + block::SIZE;
                    }
                }
                None => {
                    buf[i..].fill(b' ');
                    i = len;
                }
            },
        }
    }

    #[cfg(target_arch = "x86_64")]
    if s == TopScan {
        s = Top;
    }
    *state = s;
    Ok(())
}
