pub struct Board {
	black: u64,
	white: u64,
	kings: u64,
}

impl Board {
	pub fn new(black: u64, white: u64, kings: u64) -> Self { 
		Board { black, white, kings}
	}
	
	pub fn occupied(&self) -> u64 { self.black | self.white } // any piece present
	pub fn empty(&self) -> u64 { !(self.occupied()) }         // no piece present
	
	pub fn place_black(&mut self, sq: u64) { self.black |= sq; }
	pub fn place_white(&mut self, sq: u64) { self.white |= sq; }
	pub fn place_king(&mut self, sq: u64)  { self.kings |= sq; }
	
	pub fn remove_piece(&mut self, sq: u64) {
		self.black &= !sq;
		self.white &= !sq;
		self.kings &= !sq;
	}
	pub fn is_piece(&self, sq: u64) -> bool {self.is_black(sq) || self.is_white(sq)}
	pub fn is_black(&self, sq: u64) -> bool { (self.black & sq) != 0 }
	pub fn is_white(&self, sq: u64) -> bool { (self.white & sq) != 0 }
	pub fn is_king(&self, sq: u64) -> bool  { (self.kings & sq) != 0 }

	pub fn black(&self) -> u64 {self.black}
	pub fn white(&self) -> u64 {self.white}
	pub fn black_men(&self) -> u64 {self.black & !self.kings}
	pub fn white_men(&self) -> u64 {self.white & !self.kings}
	pub fn black_kings(&self) -> u64 {self.black & self.kings}
	pub fn white_kings(&self) -> u64 {self.white & self.kings}
	
	pub fn move_piece(&mut self, from: u64, to: u64) {
		if self.black & from != 0 { self.black ^= from | to; }
		if self.white & from != 0 { self.white ^= from | to; }
		if self.kings & from != 0 { self.kings ^= from | to; }
	}

	pub fn promote_kings(&mut self) {
		let black_back_rank: u64 = 0xF0000000; // bits 28-31
		let white_back_rank: u64 = 0x0000000F; // bits 0-3
		self.kings |= (self.black & black_back_rank) | (self.white & white_back_rank);
	}
	
	pub fn is_over(&self) -> bool { self.black==0 || self.white==0}

	pub fn to_grid(&self) -> [u8; 64] {
		let mut grid = [0u8; 64];
		for idx in 0..32 {
			let bit = 1u64 << idx;
			let row = idx / 4;
			let col = if row % 2 ==0 {idx%4*2+1} else {idx%4*2};
			let sq = col*8+row as usize;
			if self.is_black(bit) {
				if self.is_king(bit) {grid[sq] = 4;} else {[grid[sq] = 2];}
			}
			else if self.is_white(bit) {
				if self.is_king(bit) {grid[sq] = 5;} else {[grid[sq] = 3];}
			}
		}
		grid
	}
}

impl Default for Board {
	fn default() -> Self {
        Board::new(0xFFF00000, 0x00000FFF, 0)
    }
}