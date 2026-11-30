//! # Embedded Graphics Preview
//! 
//! <b>Embedded Graphics Preview</b> (<b>`embedded-graphics-preview`</b>) is an
//! add-on for [`embedded-graphics`](https://crates.io/crates/embedded-graphics)
//! that bridges the environment <b>one-to-one</b> into a <i>native</i>, system
//! window for accurate previewing.
//! 
//! Unlike
//! [`embedded-graphics-simulator`](http://crates.io/crates/embedded-graphics-simulator),
//! this implementation uses [`minifb`](https://crates.io/crates/minifb) as its
//! backend, allowing for <b><i>universal</i> compatibility</b> with
//! <b>Windows</b>, <b>macOS</b>, <b>X11</b> (Linux, FreeBSD, etc.), and
//! <b>Linux Wayland</b> out of the box <b><i>without</i> SDL2</b>.
//! 
//! # Example
//! 
//! ```rust
//! use embedded_graphic_preview::PreviewDisplay;
//! 
//! // Creating the display only requires a size.
//! let mut display = PreviewDisplay::<Rgb565>::new(Size::new(500, 300));
//! // Generic is optional and will default to `Rgb888`.
//! 
//! // Draw to this display like any other display.
//! something_drawable.draw(&mut display)?;
//! 
//! // Use a while loop to keep the display open.
//! while display.is_open() {
//!     // Put draw calls that will change over time in the while loop.
//!     something_that_needs_to_be_redrawn.draw(&mut display)?;
//! 
//!     // Make sure to repeatedly call `flush` to keep the window responsive.
//!     display.flush();
//! }
//! 
//! // There are other functions for error checking and specifying creation.
//! display.flush_checked().unwrap();
//! let other = PreviewDisplay::new_titled("My Other Preview", Size::new(60, 70));
//! ```
//! 
//! # Contributing
//! 
//! Even though this repository is at a <i>mostly</i> finished state, all ideas
//! are welcome! I try not to be picky.
//! 
//! <b>Just don't AI slope the <i>entirety</i> of your PR!!!</b>
//! 
//! # License
//! 
//! Apart from the examples <b>which were ported <i>directly</i> from</b>
//! [`embedded-graphics`](https://crates.io/crates/embedded-graphics),
//! everything here is licensed under [MIT](LICENSE).

use std::{convert::Infallible, marker::PhantomData, ops::{Deref, DerefMut}};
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
/// use embedded_graphic_preview::PreviewDisplay;
/// 
/// // Creating the display only requires a size.
/// let mut display = PreviewDisplay::<Rgb565>::new(Size::new(500, 300));
/// // Generic is optional and will default to `Rgb888`.
/// 
/// // Draw to this display like any other display.
/// something_drawable.draw(&mut display)?;
/// 
/// // Use a while loop to keep the display open.
/// while display.is_open() {
///     // Put draw calls that will change over time in the while loop.
///     something_that_needs_to_be_redrawn.draw(&mut display)?;
/// 
///     // Make sure to repeatedly call `flush` to keep the window responsive.
///     display.flush();
/// }
/// 
/// // There are other functions for error checking and specifying creation.
/// display.flush_checked().unwrap();
/// let other = PreviewDisplay::new_titled("My Other Preview", Size::new(60, 70));
/// ```
pub struct PreviewDisplay<C: PixelColor + Into<Rgb888> = Rgb888> {
    width: usize,
    height: usize,
    window: Window,
    buffer: Box<[u32]>,
    _marker: PhantomData<C>,
}

impl<C: PixelColor + Into<Rgb888>> PreviewDisplay<C> {
    /// Creates a new [`PreviewDisplay`] quick and dirty.
    pub fn new(width: u32, height: u32) -> Self {
        Self::new_checked(width, height)
            .expect("window creation for `PreviewDisplay` failed!")
    }

    /// Creates a new [`PreviewDisplay`] with the given title quick and dirty.
    pub fn new_titled(title: &str, width: u32, height: u32) -> Self {
        Self::new_titled_checked(title, width, height)
            .expect("window creation for `PreviewDisplay` failed!")
    }

    /// Creates a new [`PreviewDisplay`] and returns a [`minifb::Error`] if an
    /// error occurred.
    pub fn new_checked(width: u32, height: u32) -> minifb::Result<Self> {
        Self::new_titled_checked("Preview", width, height)
    }

    /// Creates a new [`PreviewDisplay`] with the given title and returns a
    /// [`minifb::Error`] if an error occurred.
    pub fn new_titled_checked(title: &str, width: u32, height: u32)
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
        let window = Window::new(title, width, height, options)
            .expect("preview window creation failed!");
        let buffer = vec![0; width * height].into_boxed_slice();

        Ok(Self { width, height, window, buffer, _marker: PhantomData })
    }

    /// Creates a new [`PreviewDisplay`] from the given window.
    pub fn from_window(window: Window) -> Self {
        let (width, height) = window.get_size();
        let buffer = vec![0; width * height].into_boxed_slice();

        Self { width, height, window, buffer, _marker: PhantomData }
    }

    /// Flushes the buffer to the window.
    pub fn flush(&mut self) {
        self.flush_checked()
            .expect("preview window flushing failed!");
    }

    pub fn flush_checked(&mut self) -> minifb::Result<()> {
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