use json_strip_comments::{StripComments, strip, strip_comments_in_place, strip_slice};

use std::io::{ErrorKind, Read};

fn strip_string(input: &str) -> String {
    let mut out = String::new();
    let count = StripComments::new(input.as_bytes()).read_to_string(&mut out).unwrap();
    assert_eq!(count, input.len());
    out
}

#[test]
fn block_comments() {
    let json = r#"{/* Comment */"hi": /** abc */ "bye"}"#;
    let stripped = strip_string(json);
    assert_eq!(stripped, r#"{             "hi":            "bye"}"#);
}

#[test]
fn block_comments_with_possible_end() {
    let json = r#"{/* Comment*PossibleEnd */"hi": /** abc */ "bye"}"#;
    let stripped = strip_string(json);
    assert_eq!(stripped, r#"{                         "hi":            "bye"}"#);
}

// See https://github.com/tmccombs/json-comments-rs/issues/12
// Make sure we can parse a block comment that ends with more than one "*"
#[test]
fn doc_comment() {
    let json = r##"/** C **/ { "foo": 123 }"##;
    let stripped = strip_string(json);
    assert_eq!(stripped, r##"          { "foo": 123 }"##);
}

#[test]
fn line_comments() {
    let json = r#"{
            // line comment
            "a": 4,
            # another
        }"#;

    let expected = "{
                           \n            \"a\": 4,
                     \n        }";

    assert_eq!(strip_string(json), expected);
}

#[test]
fn incomplete_string() {
    let json = r#""foo"#;
    let mut stripped = String::new();

    let err = StripComments::new(json.as_bytes()).read_to_string(&mut stripped).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn incomplete_comment() {
    let json = "/* foo ";
    let mut stripped = String::new();

    let err = StripComments::new(json.as_bytes()).read_to_string(&mut stripped).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn incomplete_comment2() {
    let json = "/* foo *";
    let mut stripped = String::new();

    let err = StripComments::new(json.as_bytes()).read_to_string(&mut stripped).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn strip_in_place() {
    let mut json = String::from(r#"{/* Comment */"hi": /** abc */ "bye"}"#);
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, r#"{             "hi":            "bye"}"#);
}

#[test]
fn trailing_comma() {
    let mut json = String::from(
        r#"{
            "a1": [1,],
            "a2": [1,/* x */],
            "a3": [
                1, // x
            ],
            "o1": {v:1,},
            "o2": {v:1,/* x */},
            "o3": {
                "v":1, // x
            },
            # another
        }"#,
    );
    strip_comments_in_place(&mut json).unwrap();

    let expected = r#"{
            "a1": [1 ],
            "a2": [1        ],
            "a3": [
                1
            ],
            "o1": {v:1 },
            "o2": {v:1        },
            "o3": {
                "v":1
            }
        }"#;

    assert_eq!(
        json.replace(|s: char| s.is_ascii_whitespace(), ""),
        expected.replace(|s: char| s.is_ascii_whitespace(), "")
    );
}

#[test]
fn nested_block_comments() {
    let json = r#"{/* /* nested */ "foo": 123 }"#;
    let stripped = strip_string(json);
    assert_eq!(stripped, r#"{                "foo": 123 }"#);
}

#[test]
fn mixed_comment_types() {
    let json = r#"{
            // line before block
            /* block comment */
            "a": 1,
            # shell comment before line
            // c line comment
            "b": 2
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains(r#""a": 1"#));
    assert!(stripped.contains(r#""b": 2"#));
}

#[test]
fn comment_like_strings() {
    let json = r##"{
            "url": "http://example.com",
            "comment": "// this is not a comment",
            "block": "/* neither is this */",
            "shell": "# nor this"
        }"##;
    let stripped = strip_string(json);
    assert!(stripped.contains("// this is not a comment"));
    assert!(stripped.contains("/* neither is this */"));
    assert!(stripped.contains(r#"# nor this"#));
}

#[test]
fn escaped_quotes_in_strings() {
    let json = r#"{
            "escaped": "He said \"hello\" to me",
            /* comment */
            "normal": "value"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains(r#"\"hello\""#));
}

#[test]
fn empty_json() {
    let json = "";
    let stripped = strip_string(json);
    assert_eq!(stripped, "");
}

#[test]
fn only_comments() {
    let json = "/* just a comment */";
    let stripped = strip_string(json);
    assert_eq!(stripped, "                    ");

    let json2 = "// only line comment";
    let stripped2 = strip_string(json2);
    assert_eq!(stripped2, "                    ");
}

#[test]
fn trailing_comma_nested_arrays() {
    let mut json = String::from(
        r#"[
            [1, 2, 3,],
            [4, 5, 6,/* comment */]
        ]"#,
    );
    strip_comments_in_place(&mut json).unwrap();

    // The comment is 13 characters: /* comment */
    // So it should be replaced with 13 spaces
    assert!(json.contains("[1, 2, 3 ]"));
    assert!(json.contains("[4, 5, 6              ]"));
}

#[test]
fn multiline_strings_with_comments() {
    let json = r#"{
            "multiline": "line1
line2", // comment after multiline string
            "next": "value"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains("line1\nline2"));
    assert!(stripped.contains(r#""next": "value""#));
}

#[test]
fn unicode_in_strings() {
    let json = r#"{
            "unicode": "Hello 世界 🌍", // comment with unicode too: 你好
            "emoji": "🎉🎊"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains("Hello 世界 🌍"));
    assert!(stripped.contains("🎉🎊"));
}

#[test]
fn comment_at_eof() {
    let json = r#"{"a": 1} // comment at end"#;
    let stripped = strip_string(json);
    assert_eq!(stripped, r#"{"a": 1}                  "#);

    let json2 = r#"{"a": 1} /* block at end"#;
    let mut stripped2 = String::new();
    let err = StripComments::new(json2.as_bytes()).read_to_string(&mut stripped2).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn consecutive_comments() {
    let json = r#"{
            // comment 1
            // comment 2
            /* block 1 *//* block 2 */
            "key": "value"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains(r#""key": "value""#));
}

#[test]
fn backslash_before_quote() {
    let json = r#"{
            "path": "C:\\", // comment
            "escaped_backslash": "\\\""
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains("C:\\\\"));
    assert!(stripped.contains("\\\\\\\""));
}

#[test]
fn invalid_comment_start() {
    let json = "/not-a-comment";
    let mut stripped = String::new();
    let err = StripComments::new(json.as_bytes()).read_to_string(&mut stripped).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn long_block_comment() {
    let comment_content = "x".repeat(10000);
    let json = format!(r#"{{/* {} */"key": "value"}}"#, comment_content);
    let stripped = strip_string(&json);
    assert!(stripped.contains(r#""key": "value""#));
    assert_eq!(stripped.len(), json.len());
}

#[test]
fn whitespace_only() {
    let json = "   \n\t  \r\n  ";
    let stripped = strip_string(json);
    assert_eq!(stripped, json);
}

#[test]
fn comment_before_colon() {
    let json = r#"{
            "key"/* comment */: "value"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains(r#""key"             : "value""#));
}

#[test]
fn comment_in_array() {
    let json = r#"[
            1, // first
            2, /* second */
            3  # third
        ]"#;
    let stripped = strip_string(json);
    assert!(stripped.contains("1,"));
    assert!(stripped.contains("2,"));
    assert!(stripped.contains("3"));
}

#[test]
fn partial_read() {
    let json = r#"{/* Comment that spans multiple reads */ "key": "value"}"#;
    let mut reader = StripComments::new(json.as_bytes());
    let mut buf = [0u8; 10];
    let mut result = Vec::new();

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => result.extend_from_slice(&buf[..n]),
            Err(_) => panic!("Unexpected error"),
        }
    }

    let stripped = String::from_utf8(result).unwrap();
    assert!(stripped.contains(r#""key": "value""#));
}

#[test]
fn read_exact_behavior() {
    use std::io::Read;

    let json = r#"{"a": 1, /* comment */ "b": 2}"#;
    let mut reader = StripComments::new(json.as_bytes());
    let mut buf = [0u8; 5];

    reader.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"{\"a\":");
}

#[test]
fn zero_sized_read() {
    let json = r#"{"key": "value"}"#;
    let mut reader = StripComments::new(json.as_bytes());
    let mut buf = [];

    let n = reader.read(&mut buf).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn strip_alias_function() {
    let mut json = String::from(r#"{/* test */ "a": 1}"#);
    strip(&mut json).unwrap();
    assert_eq!(json, r#"{           "a": 1}"#);
}

#[test]
fn invalid_escape_sequence() {
    let json = r#"{"key": "value\x"}"#;
    let stripped = strip_string(json);
    assert_eq!(stripped, json);
}

#[test]
fn multiple_string_escapes() {
    let json = r#"{"escaped": "\\\"\n\r\t", /* comment */ "next": 1}"#;
    let stripped = strip_string(json);
    assert!(stripped.contains("\\\\\\\"\\n\\r\\t"));
}

#[test]
fn large_input_streaming() {
    let mut large_json = String::from("{");
    for i in 0..1000 {
        large_json.push_str(&format!(r#""key{}": {} /* comment {} */,"#, i, i, i));
    }
    large_json.push_str(r#""final": 1000}"#);

    let stripped = strip_string(&large_json);
    assert!(stripped.contains(r#""key999": 999"#));
    assert!(stripped.contains(r#""final": 1000"#));
}

#[test]
fn comment_after_comma_in_object() {
    let mut json = String::from(
        r#"{
            "a": 1, // comment after comma
            "b": 2
        }"#,
    );
    strip_comments_in_place(&mut json).unwrap();
    assert!(json.contains(r#""a": 1,"#));
    assert!(json.contains(r#""b": 2"#));
}

#[test]
fn special_characters_in_comments() {
    let json = r#"{
            /* Special chars: @#$%^&*() */
            "key": "value",
            // More special: <>?[]{}|~`
            "key2": "value2"
        }"#;
    let stripped = strip_string(json);
    assert!(stripped.contains(r#""key": "value""#));
    assert!(stripped.contains(r#""key2": "value2""#));
}

#[test]
fn slice_api() {
    let mut json = String::from(
        r#"{
            "a": 1, // comment after comma
            "b": 2
        }"#,
    )
    .into_bytes();
    strip_slice(&mut json).unwrap();
    let json = String::from_utf8(json).unwrap();
    assert!(json.contains(r#""a": 1,"#));
    assert!(json.contains(r#""b": 2"#));
}

// Ported from https://github.com/sindresorhus/strip-json-comments/blob/main/test.js

#[test]
fn sindresorhus_replace_comments_with_whitespace() {
    assert_eq!(strip_string("//comment\n{\"a\":\"b\"}"), "         \n{\"a\":\"b\"}");
    assert_eq!(strip_string("/*//comment*/{\"a\":\"b\"}"), "             {\"a\":\"b\"}");
    assert_eq!(strip_string("{\"a\":\"b\"//comment\n}"), "{\"a\":\"b\"         \n}");
    assert_eq!(strip_string("{\"a\":\"b\"/*comment*/}"), "{\"a\":\"b\"           }");
    // Note: The Rust implementation replaces newlines in block comments with spaces,
    // unlike the JavaScript version which preserves them
    assert_eq!(strip_string("{\"a\"/*\n\n\ncomment\r\n*/:\"b\"}"), "{\"a\"                :\"b\"}");
    // Note: Same for multi-line comments
    assert_eq!(
        strip_string("/*!\n * comment\n */\n{\"a\":\"b\"}"),
        "                  \n{\"a\":\"b\"}"
    );
    assert_eq!(strip_string("{/*comment*/\"a\":\"b\"}"), "{           \"a\":\"b\"}");
}

#[test]
fn sindresorhus_dont_strip_comments_inside_strings() {
    assert_eq!(strip_string("{\"a\":\"b//c\"}"), "{\"a\":\"b//c\"}");
    assert_eq!(strip_string("{\"a\":\"b/*c*/\"}"), "{\"a\":\"b/*c*/\"}");
    assert_eq!(strip_string("{\"/*a\":\"b\"}"), "{\"/*a\":\"b\"}");
    assert_eq!(strip_string("{\"\\\"/*a\":\"b\"}"), "{\"\\\"/*a\":\"b\"}");
}

#[test]
fn sindresorhus_escaped_slashes_with_escaped_string_quote() {
    assert_eq!(
        strip_string("{\"\\\\\":\"https://foobar.com\"}"),
        "{\"\\\\\":\"https://foobar.com\"}"
    );
    assert_eq!(
        strip_string("{\"foo\\\"\":\"https://foobar.com\"}"),
        "{\"foo\\\"\":\"https://foobar.com\"}"
    );
}

#[test]
fn sindresorhus_line_endings_no_comments() {
    assert_eq!(strip_string("{\"a\":\"b\"\n}"), "{\"a\":\"b\"\n}");
    assert_eq!(strip_string("{\"a\":\"b\"\r\n}"), "{\"a\":\"b\"\r\n}");
}

#[test]
fn sindresorhus_line_endings_single_line_comment() {
    assert_eq!(strip_string("{\"a\":\"b\"//c\n}"), "{\"a\":\"b\"   \n}");
    // Note: The Rust implementation treats \r\n differently - it replaces the \r as part of comment
    assert_eq!(strip_string("{\"a\":\"b\"//c\r\n}"), "{\"a\":\"b\"    \n}");
}

#[test]
fn sindresorhus_line_endings_single_line_block_comment() {
    assert_eq!(strip_string("{\"a\":\"b\"/*c*/\n}"), "{\"a\":\"b\"     \n}");
    assert_eq!(strip_string("{\"a\":\"b\"/*c*/\r\n}"), "{\"a\":\"b\"     \r\n}");
}

#[test]
fn sindresorhus_line_endings_multi_line_block_comment() {
    // Note: The Rust implementation replaces newlines inside block comments with spaces
    assert_eq!(
        strip_string("{\"a\":\"b\",/*c\nc2*/\"x\":\"y\"\n}"),
        "{\"a\":\"b\",        \"x\":\"y\"\n}"
    );
    assert_eq!(
        strip_string("{\"a\":\"b\",/*c\r\nc2*/\"x\":\"y\"\r\n}"),
        "{\"a\":\"b\",         \"x\":\"y\"\r\n}"
    );
}

#[test]
fn sindresorhus_line_endings_works_at_eof() {
    assert_eq!(strip_string("{\r\n\t\"a\":\"b\"\r\n} //EOF"), "{\r\n\t\"a\":\"b\"\r\n}      ");
}

#[test]
fn sindresorhus_weird_escaping() {
    let input = r#"{"x":"x \"sed -e \\\"s/^.\\\\{46\\\\}T//\\\" -e \\\"s/#033/\\\\x1b/g\\\"\""}"#;
    assert_eq!(strip_string(input), input);
}

#[test]
fn sindresorhus_strips_trailing_commas() {
    let mut json = String::from("{\"x\":true,}");
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, "{\"x\":true }");

    let mut json = String::from("{\"x\":true,\n  }");
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, "{\"x\":true \n  }");

    let mut json = String::from("[true, false,]");
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, "[true, false ]");

    let mut json = String::from("{\n  \"array\": [\n    true,\n    false,\n  ],\n}");
    strip_comments_in_place(&mut json).unwrap();
    // Compare without whitespace since the implementation may vary slightly
    assert_eq!(
        json.chars().filter(|c| !c.is_whitespace()).collect::<String>(),
        "{\"array\":[true,false]}".chars().filter(|c| !c.is_whitespace()).collect::<String>()
    );

    let mut json =
        String::from("{\n  \"array\": [\n    true,\n    false /* comment */ ,\n /*comment*/ ],\n}");
    strip_comments_in_place(&mut json).unwrap();
    // Compare without whitespace
    assert_eq!(
        json.chars().filter(|c| !c.is_whitespace()).collect::<String>(),
        "{\"array\":[true,false]}".chars().filter(|c| !c.is_whitespace()).collect::<String>()
    );
}

#[test]
fn sindresorhus_malformed_block_comments() {
    // Note: The Rust implementation treats "[] */" differently than JavaScript.
    // When it sees "*/" it interprets the "/" as potentially starting a comment,
    // which causes an error. The JavaScript version is more lenient.
    let json1 = "[] */";
    let mut stripped1 = String::new();
    let result1 = StripComments::new(json1.as_bytes()).read_to_string(&mut stripped1);
    // The Rust implementation errors on this input
    assert!(result1.is_err());

    // Unclosed comment - the JavaScript version is lenient about this,
    // but the Rust implementation correctly returns an error
    let json2 = "[] /*";
    let mut stripped2 = String::new();
    let result2 = StripComments::new(json2.as_bytes()).read_to_string(&mut stripped2);
    assert!(result2.is_err());
    if let Err(err) = result2 {
        assert_eq!(err.kind(), ErrorKind::InvalidData);
    }
}

#[test]
fn sindresorhus_non_breaking_space() {
    let fixture = "{\n\t// Comment with non-breaking-space: '\u{00A0}'\n\t\"a\": 1\n\t}";
    let stripped = strip_string(fixture);
    // Should be able to parse the result
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&stripped);
    assert!(parsed.is_ok());
    if let Ok(value) = parsed {
        assert_eq!(value["a"], 1);
    }
}

#[test]
fn consecutive_commas_are_kept() {
    let mut json = String::from("[1,,]");
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, "[1,,]");

    let mut json = String::from("[1, /* x */ ,]");
    strip_comments_in_place(&mut json).unwrap();
    assert_eq!(json, "[1,         ,]");
}

#[test]
fn escape_at_chunk_boundary() {
    struct OneByte<'a>(&'a [u8]);
    impl Read for OneByte<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.0.len().min(1).min(buf.len());
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            Ok(n)
        }
    }
    let json = r#"{"a\"//": 1 /* c */}"#;
    let mut out = String::new();
    StripComments::new(OneByte(json.as_bytes())).read_to_string(&mut out).unwrap();
    assert_eq!(out, r#"{"a\"//": 1        }"#);
}

/// What `strip` does, one byte at a time.
fn strip_by_byte(json: &[u8]) -> (Vec<u8>, bool) {
    let mut out = json.to_vec();
    let mut comma = None;
    let mut i = 0;
    while i < out.len() {
        match out[i] {
            b'"' => {
                comma = None;
                i += 1;
                while i < out.len() && out[i] != b'"' {
                    i += if out[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'/' | b'#' => {
                let start = i;
                let block = match (out[i], out.get(i + 1)) {
                    (b'#', _) | (_, Some(b'/')) => false,
                    (_, Some(b'*')) => true,
                    (_, next) => {
                        let ok = next.is_none();
                        out[i] = b' ';
                        return (out, ok);
                    }
                };
                let rest = &json[i..];
                let length = if block {
                    rest[2..].windows(2).position(|w| w == b"*/").map(|at| at + 4)
                } else {
                    rest.iter().position(|&b| b == b'\n')
                };
                i = length.map_or(out.len(), |length| i + length);
                out[start..i].fill(b' ');
                continue;
            }
            b',' => comma = if comma.is_some() { None } else { Some(i) },
            b'}' | b']' => {
                if let Some(comma) = comma.take() {
                    out[comma] = b' ';
                }
            }
            byte if byte.is_ascii_whitespace() => {}
            _ => comma = None,
        }
        i += 1;
    }
    (out, true)
}

fn assert_same_as_by_byte(json: &[u8]) {
    let mut out = json.to_vec();
    let ok = strip_slice(&mut out).is_ok();
    let (expected, expected_ok) = strip_by_byte(json);
    assert_eq!(out, expected, "{:?}", String::from_utf8_lossy(json));
    assert_eq!(ok, expected_ok, "{:?}", String::from_utf8_lossy(json));
}

// Blocks of 64 bytes are scanned at once: move everything over their borders.
#[test]
fn all_offsets_in_a_block() {
    let parts: [&[u8]; 23] = [
        b"[1,]",
        b"[1, \n\t\r\x0C ]",
        b"[1,,]",
        b"[1,,,]",
        b"[1,\x01]",
        b"[1,\x0B]",
        b"[1,/* , */]",
        b"[1,/***/ /**/]",
        b"[1,/* \" */ \"/*\",]",
        b"[1,/*//a//*/ ]",
        b"[1,/*/*/ ]",
        b"[1,// ]\n]",
        b"[1,# ]\n/**/ ]",
        b"[1 /x,]",
        br#"["\\",]"#,
        br#"["\n", "\n\"",]"#,
        br#"["\\\"",]"#,
        br#"[\"",]",]"#,
        br#"{"a": ",]", "b": "//",}"#,
        b"[1,]/x,]",
        b"[1,]\"open",
        b"[1,] /* open",
        "[\"世界\",]".as_bytes(),
    ];
    for part in parts {
        for before in 0..140 {
            for after in [0, 1, 50, 70, 130] {
                for (open, fill, close) in [("", b' ', ""), ("\"", b'x', "\""), ("\"", b'\\', "\"")]
                {
                    let mut json = open.as_bytes().to_vec();
                    json.resize(json.len() + before, fill);
                    json.extend_from_slice(close.as_bytes());
                    json.extend_from_slice(part);
                    json.resize(json.len() + after, b' ');
                    json.extend_from_slice(b"]");
                    assert_same_as_by_byte(&json);
                }
            }
        }
    }
}

#[test]
fn long_whitespace_after_comma() {
    for length in [60, 64, 128, 1000] {
        for byte in [" ", "\n", "\x01", "\x0B"] {
            let space = " ".repeat(length);
            assert_same_as_by_byte(format!("[1,{space}{byte}{space}]").as_bytes());
            assert_same_as_by_byte(format!("[1,{space}{byte}{space}/* */]").as_bytes());
        }
    }
}

#[test]
fn random_input() {
    let parts: [&str; 24] = [
        "\"",
        "\"",
        "\"a\"",
        "\"key\": ",
        "\\",
        "\\\"",
        ",",
        ",",
        ",\n    ",
        "]",
        "}",
        "[",
        "{",
        "/",
        "//",
        "/*",
        "*/",
        "#",
        "\n",
        " ",
        "\t",
        "\x01",
        "1",
        "a long run of other bytes ",
    ];
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 32) as usize % below
    };
    for _ in 0..20_000 {
        // With fewer kinds of parts, comments and errors do not end every input early.
        let kinds: Vec<&str> = (0..=next(8)).map(|_| parts[next(parts.len())]).collect();
        let json: String = (0..next(120)).map(|_| kinds[next(kinds.len())]).collect();
        assert_same_as_by_byte(json.as_bytes());
    }
}
