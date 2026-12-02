 //! # Embedded Graphics Preview
//! 
//! <b>Embedded Graphics Preview</b>
//! ([<b>`embedded-graphics-preview`</b>](https://crates.io/crates/embedded-graphics-preview))
//! is an add-on for [`embedded-graphics`](https://crates.io/crates/embedded-graphics)
//! that embeds the real environment into a native, system window for accurate
//! previewing.
//! 
//! This implementation uses [`minifb`](https://crates.io/crates/minifb) as its
//! backend, allowing for greater compatibility across <b>Windows</b>, <b>macOS</b>, 
//! <b>X11</b> (Linux, FreeBSD, etc.), and <b>Linux Wayland</b> out of the box, and 
//! <b><i>without</i> SDL2</b>.
//! 
//! # Example
//! 
//! ```toml
//! [dependencies]
//! embedded-graphics-preview = "1.1"
//! ```
//! 
//! ```rust
//! use embedded_graphics_preview::PreviewDisplay;
//! 
//! // Creating an `Rgb888` preview display only requires a width and height.
//! let mut display = PreviewDisplay::new(500, 300);
//! 
//! // Use `with_color` functions to specify color-mapping.
//! let mut bi_display = PreviewDisplay::<BinaryColor>::with_color_new(300, 100);
//! 
//! // Draw to the display like any other display.
//! something_drawable.draw(&mut display)?;
//! 
//! // Use a while loop if the display needs to update over time. (optional)
//! while display.is_open() {
//!     // Put draw calls that will change over time in the while loop.
//!     something_that_needs_to_be_redrawn.draw(&mut display)?;
//! 
//!     // Repeatedly call `flush` to keep the window responsive and the
//!     // frame-buffer flushing.
//!     display.flush();
//! }
//! 
//! // Use other functions if error handling or creation specifying is needed.
//! display.try_flush().unwrap();
//! let other = PreviewDisplay::new_titled("My Other Preview", 600, 700);
//! ```
//! 
//! # Contributing
//! 
//! Even though this repository is at a mostly finished state, all ideas are
//! welcome! I <i>try</i> not to be picky.
//! 
//! <b>Just don't AI slope the entirety of your PR!!!</b>
//! 
//! # License
//! 
//! Apart from the examples ported directly from
//! [`embedded-graphics`](https://crates.io/crates/embedded-graphics), everything
//! here is licensed under [MIT](LICENSE).
//! 
//! ```
//! MIT License
//! 
//! Copyright (c) 2026 Portal (Lewie Boyce)
//! 
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//! 
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//! 
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.
//! ```
use std::{
    convert::Infallible, marker::PhantomData, ops::{Deref, DerefMut},
    thread
};
use embedded_graphics::{
    Pixel, draw_target::DrawTarget, geometry::{OriginDimensions, Size},
    pixelcolor::{PixelColor, Rgb888, RgbColor}
};
use minifb::{Scale, Window, WindowOptions};

/// Display type for previewing a real `embedded-graphics` environment in a
/// native, system window.
/// 
/// # Example
/// ```
/// use embedded_graphics_preview::PreviewDisplay;
/// 
/// // Creating an `Rgb888` preview display only requires a width and height.
/// let mut display = PreviewDisplay::new(500, 300);
/// 
/// // Use `with_color` functions to specify color-mapping.
/// let mut bi_display = PreviewDisplay::<BinaryColor>::with_color_new(300, 100);
/// 
/// // Draw to the display like any other display.
/// something_drawable.draw(&mut display)?;
/// 
/// // Use a while loop if the display needs to update over time. (optional)
/// while display.is_open() {
///     // Put draw calls that will change over time in the while loop.
///     something_that_needs_to_be_redrawn.draw(&mut display)?;
/// 
///     // Repeatedly call `flush` to keep the window responsive and the
///     // frame-buffer flushing.
///     display.flush();
/// }
/// 
/// // Use other functions if error handling or creation specifying is needed.
/// display.try_flush().unwrap();
/// let other = PreviewDisplay::new_titled("My Other Preview", 600, 700);
/// ```
pub struct PreviewDisplay<C: PixelColor + Into<Rgb888> = Rgb888> {
    width:   usize,
    height:  usize,
    window:  Window,
    buffer:  Box<[u32]>,
    _marker: PhantomData<C>,
}

impl PreviewDisplay {
    /// Creates a new [`PreviewDisplay`], quick and dirty.
    pub fn new(width: u32, height: u32) -> Self {
        Self::with_color_new(width, height)
    }

    /// Creates a new [`PreviewDisplay`], returning [`minifb::Error`] if
    /// occurred.
    pub fn try_new(width: u32, height: u32) -> minifb::Result<Self> {
        Self::try_with_color_new(width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the provided title, quick and
    /// dirty.
    pub fn new_titled(title: &str, width: u32, height: u32) -> Self {
        Self::with_color_new_titled(title, width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the provided title, returning
    /// [`minifb::Error`] if occurred.
    pub fn try_new_titled(title: &str, width: u32, height: u32)
    -> minifb::Result<Self> {
        Self::try_with_color_new_titled(title, width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the provided window.
    pub fn from_window(window: Window) -> Self {
        Self::from_window_with_color(window)
    }
}

impl<C: PixelColor + Into<Rgb888>> PreviewDisplay<C> {
    /// Creates a new [`PreviewDisplay`] with the provided color-mapping, quick
    /// and dirty.
    pub fn with_color_new(width: u32, height: u32) -> Self {
        Self::with_color_new_titled("Preview", width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the provided color-mapping,
    /// returning a [`minifb::Error`] if occurred.
    pub fn try_with_color_new(width: u32, height: u32) -> minifb::Result<Self> {
        Self::try_with_color_new_titled("Preview", width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the provided color-mapping and
    /// title, quick and dirty.
    pub fn with_color_new_titled(title: &str, width: u32, height: u32) -> Self {
        Self::try_with_color_new_titled(title, width, height)
            .expect("window creation for `PreviewDisplay` failed!")
    }

    /// Creates a new [`PreviewDisplay`] with the provided color-mapping and
    /// title, returning a [`minifb::Error`] if occurred.
    pub fn try_with_color_new_titled(title: &str, width: u32, height: u32)
    -> minifb::Result<Self> {
        let (width, height) = (width as usize, height as usize);

        let scale = match (width, height) {
            _ if width < 125 && height < 125 => Scale::X8,
            _ if width < 250 && height < 250 => Scale::X4,
            _ if width < 500 && height < 500 => Scale::X2,
            _ => Scale::X1
        };

        let options = WindowOptions {
            borderless: false,
            title: true,
            resize: false,
            scale,
            ..Default::default()
        };
        
        let window = Window::new(title, width, height, options)?;
        let buffer = vec![0; width * height].into_boxed_slice();

        Ok(Self { width, height, window, buffer, _marker: PhantomData })
    }

    /// Creates a new [`PreviewDisplay`] with the provided color-mapping and
    /// window.
    pub fn from_window_with_color(window: Window) -> Self {
        let (width, height) = window.get_size();
        let buffer = vec![0; width * height].into_boxed_slice();

        Self { width, height, window, buffer, _marker: PhantomData }
    }

    /// Flushes the frame-buffer to the window.
    pub fn flush(&mut self) {
        self.try_flush()
            .expect("flushing `PreviewDisplay` to window failed!");
    }

    /// Flushes the frame-buffer to the window, returning a [`minifb::Error`]
    /// if occurred.
    pub fn try_flush(&mut self) -> minifb::Result<()> {
        self.window.update_with_buffer(&self.buffer, self.width, self.height)
    }
}

impl<C: PixelColor + Into<Rgb888>> OriginDimensions for PreviewDisplay<C> {
    fn size(&self) -> embedded_graphics::prelude::Size {
        Size::new(self.width as u32, self.height as u32)
    }
}

impl<C: PixelColor + Into<Rgb888>> DrawTarget for PreviewDisplay<C> {
    type Color = C;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where I: IntoIterator<Item = Pixel<Self::Color>> {
        for Pixel(pos, col) in pixels {
            if pos.x >= 0 && pos.y >= 0 {
                let (x, y) = (pos.x as usize, pos.y as usize);
                if x < self.width && y < self.height {
                    let rgb = col.into();
                    let xrgb = u32::from_be_bytes(
                        [0, rgb.r(), rgb.g(), rgb.b()]
                    );

                    self.buffer[x + (y * self.width)] = xrgb;
                }
            }
        }

        Ok(())
    }
}

impl<C: PixelColor + Into<Rgb888>> Deref for PreviewDisplay<C> {
    type Target = Window;

    fn deref(&self) -> &Self::Target {
        &self.window
    }
}

impl<C: PixelColor + Into<Rgb888>> DerefMut for PreviewDisplay<C> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.window
    }
}

impl<C: PixelColor + Into<Rgb888>> Drop for PreviewDisplay<C> {
    fn drop(&mut self) {
        if !thread::panicking() {
            while self.is_open() {
                self.flush();
            }
        }
    }
}