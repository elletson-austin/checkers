use crate::board::Board;

pub struct Canvas {
	pub buffer: Vec<u32>,
	pub width: u32,
	pub height: u32,
}

impl Canvas {
	pub fn new(width: u32, height: u32) -> Self {
		let buffer = Vec::new();
		Canvas { buffer, width, height }
	}
}

const DARK_SQUARE:  u32 = 0x00_56_30_1E;
const LIGHT_SQUARE: u32 = 0x00_F0_D9_B5;
const BLACK_PIECE:  u32 = 0x00_20_20_20;
const WHITE_PIECE:  u32 = 0x00_E8_E8_E8;
const BLACK_KING:   u32 = 0x00_40_40_FF;
const WHITE_KING:   u32 = 0x00_FF_40_40;

pub fn draw_buffer(board: &Board, width: u32, height: u32) -> Vec<u32> {
	let mut buffer = vec![0u32; (width * height) as usize];
	let grid = board.to_grid();
	let tile_dim = height / 8;
	let board_left = width / 2 - height / 2;

	for row in 0..8u32 {
		for col in 0..8u32 {
			let x = board_left + col * tile_dim;
			let y = row * tile_dim;

			let is_dark = (row + col) % 2 == 1;
			let tile_color = if is_dark { DARK_SQUARE } else { LIGHT_SQUARE };
			draw_rectangle(&mut buffer, width, x, y, tile_dim, tile_dim, tile_color);

			let piece_color = match grid[(row * 8 + col) as usize] {
				2 => BLACK_PIECE,
				3 => WHITE_PIECE,
				4 => BLACK_KING,
				5 => WHITE_KING,
				_ => 0,
			};
			if piece_color != 0 {
				let cx = x + tile_dim / 2;
				let cy = y + tile_dim / 2;
				let r = tile_dim * 2 / 5;
				draw_circle(&mut buffer, width, cx, cy, r, piece_color);
			}
		}
	}

	buffer
}

pub fn draw_circle(buffer: &mut Vec<u32>, buf_width: u32, cx: u32, cy: u32, r: u32, color: u32) {
	let r2 = (r * r) as i64;
	let cx = cx as i64;
	let cy = cy as i64;
	for dy in -(r as i64)..=(r as i64) {
		for dx in -(r as i64)..=(r as i64) {
			if dx * dx + dy * dy <= r2 {
				let px = cx + dx;
				let py = cy + dy;
				if px >= 0 && py >= 0 {
					let idx = (py as u32 * buf_width + px as u32) as usize;
					if idx < buffer.len() {
						buffer[idx] = color;
					}
				}
			}
		}
	}
}

pub fn draw_rectangle(buffer: &mut Vec<u32>, buf_width: u32, x: u32, y: u32, w: u32, h: u32, color: u32) {
	for py in y.. y+h {
		for px in x.. x+w {
			let idx = (py * buf_width + px) as usize;
			if idx < buffer.len() {
				buffer[idx] = color;
			}
		}
	}
}
