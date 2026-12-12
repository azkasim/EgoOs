use bootloader_api::info::{FrameBuffer, FrameBufferInfo};
use core::fmt::{self, Write};
use spin::Mutex;
use noto_sans_mono_bitmap::{get_raster, get_raster_width, FontWeight, RasterHeight};

const FONT_SIZE: RasterHeight = RasterHeight::Size16;
const FONT_WEIGHT: FontWeight = FontWeight::Regular;
const CHAR_WIDTH: usize = get_raster_width(FONT_WEIGHT, FONT_SIZE);
const LINE_HEIGHT: usize = FONT_SIZE as usize;
const MARGIN: usize = 8;

pub static WRITER: Mutex<Option<Writer>> = Mutex::new(None);

pub struct Writer {
    buffer: &'static mut [u8],
    info: FrameBufferInfo,
    x: usize,
    y: usize,
}


impl Writer {
    pub fn new(framebuffer: FrameBuffer) -> Writer {
        let info = framebuffer.info();
        let buffer = framebuffer.into_buffer();
        let mut writer = Writer { buffer, info, x: MARGIN, y: MARGIN };
        writer.clear();
        writer
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0);
        self.x = MARGIN;
        self.y = MARGIN;
    }

     fn newline(&mut self) {
        self.x = MARGIN;
        self.y += LINE_HEIGHT;
    }

    fn scroll(&mut self) {
        let row_bytes = self.info.stride * self.info.bytes_per_pixel;
        let shift = LINE_HEIGHT * row_bytes;
        self.buffer.copy_within(shift.., 0);
        let len = self.buffer.len();
        self.buffer[len - shift..].fill(0);
        self.y -= LINE_HEIGHT;
    }

        pub fn backspace(&mut self) {
        if self.x >= MARGIN + CHAR_WIDTH {
            self.x -= CHAR_WIDTH;
            for row in 0..LINE_HEIGHT {
                for col in 0..CHAR_WIDTH {
                    self.write_pixel(self.x + col, self.y + row, 0);
                }
            }
        }
    }


    fn write_char(&mut self, c: char) {
        match c {
            '\n' => self.newline(),
            c => {
                if self.x + CHAR_WIDTH > self.info.width - MARGIN {
                    self.newline();
                }
                while self.y + LINE_HEIGHT > self.info.height - MARGIN {
                    self.scroll();
                }
                let glyph = match get_raster(c, FONT_WEIGHT, FONT_SIZE) {
                    Some(glyph) => glyph,
                    None => get_raster('?', FONT_WEIGHT, FONT_SIZE).unwrap(),
                };
                for (row, line) in glyph.raster().iter().enumerate() {
                    for (col, brightness) in line.iter().enumerate() {
                        self.write_pixel(self.x + col, self.y + row, *brightness);
                    }
                }
                self.x += CHAR_WIDTH;
            }
        }
    }

    fn write_pixel(&mut self, x: usize, y: usize, brightness: u8) {
        let bytes_per_pixel = self.info.bytes_per_pixel;
        let offset = (y * self.info.stride + x) * bytes_per_pixel;
        for i in 0..bytes_per_pixel.min(3) {
            self.buffer[offset + i] = brightness;
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for c in text.chars() {
            self.write_char(c);
        }
        Ok(())
    }
}


pub fn init(framebuffer: FrameBuffer) {
    let writer = Writer::new(framebuffer);
    *WRITER.lock() = Some(writer);
}

pub fn _print(args: fmt::Arguments) {
    x86_64::instructions::interrupts::without_interrupts(|| {
        if let Some(ref mut writer) = *WRITER.lock() {
            writer.write_fmt(args).unwrap();
        }
    });
}

pub fn clear_screen() {
    x86_64::instructions::interrupts::without_interrupts(|| {
        if let Some(ref mut writer) = *WRITER.lock() {
            writer.clear();
        }
    });
}

pub fn backspace() {
    x86_64::instructions::interrupts::without_interrupts(|| {
        if let Some(ref mut writer) = *WRITER.lock() {
            writer.backspace();
        }
    });
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::framebuffer::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}