# JSON Strip Comments

[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]

[crates-badge]: https://img.shields.io/crates/d/json-strip-comments?label=crates.io
[crates-url]: https://crates.io/crates/json-strip-comments
[docs-badge]: https://img.shields.io/docsrs/json-strip-comments
[docs-url]: https://docs.rs/json-strip-comments

A fork of a fork for stripping JSON comments and trailing commas in place:

* https://github.com/tmccombs/json-comments-rs
* https://github.com/parcel-bundler/parcel/pull/9032

## Example

```rust
use serde_json::Value;

fn main() {
    let mut data = String::from(
        r#"
     {
         "name": /* full */ "John Doe",
         "age": 43, # hash comment
         "phones": [
             "+44 1234567", // work phone
             "+44 2345678", // home phone
         ], /** comment **/
     }"#,
    );

    json_strip_comments::strip(&mut data).unwrap();
    let value: Value = serde_json::from_str(&data).unwrap();

    println!("{value}");
}
```

## License

Licensed under the [Apache License, Version 2.0](https://github.com/oxc-project/json-strip-comments/blob/main/LICENSE).

* Copyright © 2024-present VoidZero Inc. & Contributors
* Copyright © 2023 Devon Govett & Parcel contributors (Parcel fork)
* Copyright © 2019-2023 Thayne McCombs & Contributors (original `json-comments-rs`)

# [Sponsored By](https://oxc.rs/sponsor)

<p align="center">
  <a href="https://oxc.rs/sponsor">
    <img src="https://raw.githubusercontent.com/oxc-project/sponsors/main/sponsors.svg" alt="Our sponsors" />
  </a>
</p>
