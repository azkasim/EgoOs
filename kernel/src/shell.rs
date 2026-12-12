use crate::println;
use spin::Mutex;

pub fn run_command(line: &str) {
    if let Some(rest) = line.strip_prefix("echo ") {
        println!("{}", rest);
        return;
    }
    match line {
        "help" => println!("commands: help, about, echo <text>, clear"),
        "about" => println!("EgoOS Built by me rust WITH NO knowledge"),
        "clear" => crate::framebuffer::clear_screen(),
        "" => {}
        _ => println!("unknown command: {}", line),
    }
}

pub static LINE: Mutex<LineBuffer> = Mutex::new(LineBuffer::new());

pub struct LineBuffer {
    data: [u8; 64],
    len: usize,
}

impl LineBuffer {
    pub const fn new() -> LineBuffer {
        LineBuffer { data: [0; 64], len: 0 }
    }

    pub fn push(&mut self, c: char) {
        if self.len < 64 && c.is_ascii() {
            self.data[self.len] = c as u8;
            self.len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.data[..self.len]).unwrap_or("")
    }
}
