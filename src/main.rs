#![no_main]
#![no_std]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::time::Duration;
use log::info;
use uefi::prelude::*;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};
use uefi::{Result, boot};

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn new(x: f32, y: f32) -> Self {
        Self{x, y}
    }
}

struct Buffer {
    width: usize,
    height: usize,
    pixels: Vec<BltPixel>,
}

impl Buffer {

    // Create a new `Buffer``
    fn new(width: usize, height: usize) -> Self{
        Buffer{
            width,
            height,
            pixels: vec![BltPixel::new(0, 0, 0); width * height],
        }
    }

    // Get single pixel
    fn pixel(&mut self, x: usize, y: usize) -> Option<&mut BltPixel> {
        self.pixels.get_mut(y * self.width + x)
    }

    // Blit the buffer to the framebuffer
    fn blit(&self, gop: &mut GraphicsOutput) -> Result {
        gop.blt( BltOp::BufferToVideo { 
            buffer: &self.pixels, 
            src: BltRegion::Full, 
            dest: (0,0), 
            dims: (self.width, self.height) 
        })
    }

    //Update one pixel to framebuffer
    fn blit_pixel(&self, gop: &mut GraphicsOutput, coords: (usize, usize)) -> Result {
        gop.blt( BltOp::BufferToVideo { 
            buffer: &self.pixels, 
            src: BltRegion::SubRectangle {
                 coords, 
                 px_stride: self.width 
            }, 
            dest: coords, 
            dims: (1, 1) 
        })
    }
}

fn draw_background() -> Result {
    // Open Graphics Output Proctocol (GOP)
    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle)?;

    // Create framebuffer
    let (width, height) = gop.current_mode_info().resolution();
    let mut buffer = Buffer::new(width, height);

    // Clear framebuffer
    for y in 0..height {
            for x in 0..width {
            let pixel = buffer.pixel(x, y).unwrap();
            pixel.red = 0u8;
            pixel.green = 0u8;
            pixel.blue = 0u8;
            }
        }
        buffer.blit(&mut gop);
    boot::stall(Duration::from_secs(1));     

    loop {
        for (r,g,b) in [
            (255u8,0u8,0u8),
            (0,255,0),
            (0,0,255),
            (255,255,0),
            (255,0,255),
            (0,255,255),
            (0,0,0)
        ] {
            for y in 0..height {
                for x in 0..width {
                    let pixel = buffer.pixel(x, y).unwrap();
                    pixel.red = r;
                    pixel.green = g;
                    pixel.blue = b;
                }
            }
            buffer.blit(&mut gop);
            boot::stall(Duration::from_secs(1));
        }
    }    
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    info!("UEFI GOP Test Application Start!");

    // Disable watchdog timeout(default is 300s)
    uefi::boot::set_watchdog_timer(0, 0x100000, None);

    boot::stall(Duration::from_secs(3));
    draw_background();
    boot::stall(Duration::from_secs(5));
    Status::SUCCESS
}
