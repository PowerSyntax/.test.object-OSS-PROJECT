# TestObject (.test.object)

Experimental object assertion format and CLI, written in Rust. Licensed under 0BSD.

## Syntax (v0.1.0)
Each statement occupies one line. Comments begin with #. Object literals and expected values use JSON syntax; the surrounding assertion language is distinct from JSON. Paths use JSON Pointer (RFC 6901).

```text
object {"name":"Act","active":true}
expect /name == "Act"
exists /active
```

## Run
Download the binary artifact for your OS from GitHub Actions, extract it, then run:
```sh
chmod +x testobject
./testobject examples/demo.test.object
```
On Windows use testobject.exe instead. Rust is only needed to build from source: cargo build --release. Failed assertions return a nonzero exit code.

This is an experimental format, not yet registered with GitHub Linguist or editors.
