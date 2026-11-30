![Embedded Graphics Preview](assets/logo.svg)

# Embedded Graphics Preview

<b>Embedded Graphics Preview</b> (<b>`embedded-graphics-preview`</b>) is an
add-on for [`embedded-graphics`](https://crates.io/crates/embedded-graphics)
that bridges the environment <b>one-to-one</b> into a <i>native</i>, system
window for accurate previewing.

Unlike
[`embedded-graphics-simulator`](http://crates.io/crates/embedded-graphics-simulator),
this implementation uses [`minifb`](https://crates.io/crates/minifb) as its
backend, allowing for <b><i>universal</i> compatibility</b> with <b>Windows</b>,
<b>macOS</b>, <b>X11</b> (Linux, FreeBSD, etc.), and <b>Linux Wayland</b> out of
the box <b><i>without</i> SDL2</b>.

# Example

```rust
use embedded_graphic_preview::PreviewDisplay;

// Creating the display only requires a size.
let mut display = PreviewDisplay::<Rgb565>::new(Size::new(500, 300));
// Generic is optional and will default to `Rgb888`.

// Draw to this display like any other display.
something_drawable.draw(&mut display)?;

// Use a while loop to keep the display open.
while display.is_open() {
    // Put draw calls that will change over time in the while loop.
    something_that_needs_to_be_redrawn.draw(&mut display)?;

    // Make sure to repeatedly call `flush` to keep the window responsive.
    display.flush();
}

// There are other functions for error checking and specifying creation.
display.flush_checked().unwrap();
let other = PreviewDisplay::new_titled("My Other Preview", Size::new(60, 70));
```

# Contributing

Even though this repository is at a <i>mostly</i> finished state, all ideas are
welcome! I try not to be picky.

<b>Just don't AI slope the <i>entirety</i> of your PR!!!</b>

# License

Apart from the examples <b>which were ported <i>directly</i> from</b>
[`embedded-graphics`](https://crates.io/crates/embedded-graphics), everything
here is licensed under [MIT](LICENSE).

```
MIT License

Copyright (c) 2026 Portal (Lewie Boyce)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Oh, and shout out to the
[`embedded-graphics`](http://crates.io/crates/embedded-graphics) team! They be
doin dark magic or somethin.