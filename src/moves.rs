use crate::board::Board;

const LEFT_EDGE:  u64 = 0x01010101;  // squares that can't move left  (0,8,16,24)
const RIGHT_EDGE: u64 = 0x80808080;  // squares that can't move right (7,15,23,31)
const EVEN_ROWS:  u64 = 0x0F0F0F0F;  // squares
const ODD_ROWS:   u64 = 0xF0F0F0F0;

#[derive(PartialEq)]
pub struct Move {
	from: u64,
	to: u64,
	captured: u64,
}

fn shift_left(pieces: u64) -> u64 {
	(pieces & EVEN_ROWS) << 3 | (pieces & ODD_ROWS) << 4
}

fn shift_right(pieces: u64) -> u64 {
	(pieces & EVEN_ROWS) << 4 | (pieces & ODD_ROWS) << 5
}

fn shift_left_back(pieces: u64) -> u64 {
    (pieces & EVEN_ROWS) >> 4 | (pieces & ODD_ROWS) >> 3
}

fn shift_right_back(pieces: u64) -> u64 {
    (pieces & EVEN_ROWS) >> 5 | (pieces & ODD_ROWS) >> 4
}

pub fn is_legal(mv: &Move, board: &Board, blacks_turn: bool) -> bool {
	legal_moves(board, blacks_turn).contains(mv)
}

pub fn legal_jumps(board: &Board, blacks_turn: bool) -> Vec<Move> {
	let mut moves = Vec::new();
	let empty = board.empty();
	let ally  = if blacks_turn { board.black()  } else { board.white()  };
	let kings = if blacks_turn { board.black_kings() } else { board.white_kings() };
	let enemy = if blacks_turn { board.white()       } else { board.black()       };

	// forward left
	let captured_left = shift_left(ally & !LEFT_EDGE) & enemy;
	let landings_left = shift_left(captured_left & !LEFT_EDGE) & empty;
	
	let mut bits = landings_left;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = shift_left_back(to);
	    let from     = shift_left_back(captured);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	
	// forward right
	let captured_right = shift_right(ally & !RIGHT_EDGE) & enemy;
	let landings_right = shift_right(captured_right & !RIGHT_EDGE) & empty;
	
	let mut bits = landings_right;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = shift_right_back(to);
	    let from     = shift_right_back(captured);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	
	// backward right
	let captured_back_right = shift_left_back(kings & !RIGHT_EDGE) & enemy;
	let landings_back_right = shift_left_back(captured_back_right & !RIGHT_EDGE) & empty;

	let mut bits = landings_back_right;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = shift_left(to);
	    let from     = shift_left(captured);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	
	// backward left
	let captured_back_left = shift_right_back(kings & !LEFT_EDGE) & enemy;
	let landings_back_left = shift_right_back(captured_back_left & !LEFT_EDGE) & empty;

	let mut bits = landings_back_left;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = shift_right(to);
	    let from     = shift_right(captured);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	moves
}

pub fn legal_moves(board: &Board, blacks_turn: bool) -> Vec<Move> {
	
	let jumps = legal_jumps(board, blacks_turn);
	if !jumps.is_empty() { return jumps; }
	
	let mut moves = Vec::new(); // no jump moves
	
	let empty = board.empty();
	let ally  = if blacks_turn { board.black()  } else { board.white()  };
	let kings = if blacks_turn { board.black_kings() } else { board.white_kings() };

	// forward left	
	let mut bits = shift_left(ally & !LEFT_EDGE) & empty;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = 0;
	    let from     = shift_left_back(to);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	
	// forward right
	let mut bits = shift_right(ally & !RIGHT_EDGE) & empty;
	while bits != 0 {
	    let to       = 1u64 << bits.trailing_zeros();
	    let captured = 0;
	    let from     = shift_right_back(to);
	    moves.push(Move { from, to, captured });
	    bits &= bits - 1;
	}
	
	// backward right (kings only)
	let mut bits = shift_left_back(kings & !RIGHT_EDGE) & empty;
	while bits != 0 {
	    let to   = 1u64 << bits.trailing_zeros();
	    let from = shift_left(to);
	    moves.push(Move { from, to, captured: 0 });
	    bits &= bits - 1;
	}

	// backward left (kings only)
	let mut bits = shift_right_back(kings & !LEFT_EDGE) & empty;
	while bits != 0 {
	    let to   = 1u64 << bits.trailing_zeros();
	    let from = shift_right(to);
	    moves.push(Move { from, to, captured: 0 });
	    bits &= bits - 1;
	}
	moves
}