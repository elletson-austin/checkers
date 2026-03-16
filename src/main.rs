use minifb::{Window, WindowOptions, Key};
mod board;
mod moves;
mod graphics;

fn main() {
	
	let WIDTH: usize = 800;
	let HEIGHT: usize = 800;
	let tile_width = WIDTH / 8;
	let tile_height = WIDTH / 8;
	let mut buffer = vec!(0u32;HEIGHT*WIDTH);
	
	let board = board::Board::default();
	
	let window_options = WindowOptions::default();
    let mut window = Window::new( "Checkers", WIDTH, HEIGHT, window_options).unwrap();
    
    while window.is_open() &!window.is_key_down(Key::Escape) {
    	// 1. update game state
        // 2. draw into buf
        // 3. push buf to screen
        buffer = graphics::draw_buffer(&board, WIDTH as u32, HEIGHT as u32);
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    	
    
    }
}
