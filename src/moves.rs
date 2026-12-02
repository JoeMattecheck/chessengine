/*
This file contains the movement logic for chess pieces.

Piece representation:
King   = 10
Queen  = 9
Rook   = 5
Knight = 4
Bishop = 3
Pawn   = 1

Negative values represent black pieces.
Positive values represent white pieces.
*/

/* Tracks whether each player can still castle */

#[derive(Clone, Copy)]
pub struct CastlingRights {
    pub white_king_moved: bool,
    pub black_king_moved: bool,

    pub white_king_rook_moved: bool,
    pub white_queen_rook_moved: bool,

    pub black_king_rook_moved: bool,
    pub black_queen_rook_moved: bool,
}

impl CastlingRights {
    pub fn new() -> Self {
        Self {
            white_king_moved: false,
            black_king_moved: false,

            white_king_rook_moved: false,
            white_queen_rook_moved: false,

            black_king_rook_moved: false,
            black_queen_rook_moved: false,
        }
    }
}

// Identifies the piece at a given position
pub fn identify_piece(board: &[[i32; 8]; 8], row: usize, col: usize) -> i32 {
    board[row][col]
}

// Checks whether a selected piece has at least one valid move

pub fn has_valid_moves(
    board: &mut [[i32; 8]; 8],
    row: usize,
    col: usize,
    rights: &CastlingRights,
) -> bool {
    for row2 in 0..8 {
        for col2 in 0..8 {
            if is_legal_move(board, row, col, row2, col2, rights) {
                return true;
            }
        }
    }

    false
}

// Checks whether a player has any legal moves available
pub fn has_any_legal_moves(
    board: &mut [[i32; 8]; 8],
    white_player: bool,
    rights: &CastlingRights,
) -> bool {
    // Search every square on the board
    for row in 0..8 {
        for col in 0..8 {
            let piece = board[row][col];

            // Skip empty squares and opposing pieces
            if piece == 0 || (piece > 0) != white_player {
                continue;
            }

            // Check whether this piece has a legal move
            if has_valid_moves(board, row, col, rights) {
                return true;
            }
        }
    }

    // No legal moves found
    false
}

// Determines whether a player is in checkmate
pub fn is_checkmate(
    board: &mut [[i32; 8]; 8],
    white_player: bool,
    rights: &CastlingRights,
) -> bool {
    // Checkmate requires the king to be in check
    if !is_in_check(board, white_player) {
        return false;
    }

    // Check whether the player has any legal moves
    !has_any_legal_moves(board, white_player, rights)
}

// Determines whether a player is in stalemate
pub fn is_stalemate(
    board: &mut [[i32; 8]; 8],
    white_player: bool,
    rights: &CastlingRights,
) -> bool {
    // Stalemate cannot occur if the king is in check
    if is_in_check(board, white_player) {
        return false;
    }

    // Stalemate occurs when no legal moves are available
    !has_any_legal_moves(board, white_player, rights)
}

// Checks whether a destination belongs to the current player
fn is_friendly_piece(board: &[[i32; 8]; 8], row: usize, col: usize, piece: i32) -> bool {
    board[row][col] != 0 && (board[row][col] > 0) == (piece > 0)
}

// Checks whether the squares between two positions are empty
fn path_clear(board: &[[i32; 8]; 8], row: usize, col: usize, row2: usize, col2: usize) -> bool {
    let row_diff = row2 as isize - row as isize;
    let col_diff = col2 as isize - col as isize;

    let row_step = row_diff.signum();
    let col_step = col_diff.signum();

    let mut current_row = row as isize + row_step;
    let mut current_col = col as isize + col_step;

    // Stop before reaching the destination
    while current_row != row2 as isize || current_col != col2 as isize {
        if board[current_row as usize][current_col as usize] != 0 {
            return false;
        }

        current_row += row_step;
        current_col += col_step;
    }

    true
}

pub fn is_square_attacked(
    board: &[[i32; 8]; 8],
    target_row: usize,
    target_col: usize,
    attacking_white: bool,
) -> bool {
    for row in 0..8 {
        for col in 0..8 {
            let piece = board[row][col];

            // Skip empty squares and pieces belonging
            // to the wrong player
            if piece == 0 || (piece > 0) != attacking_white {
                continue;
            }

            let attacked = match piece.abs() {
                // Rook
                5 => is_valid_rook_move(board, row, col, target_row, target_col),

                // Bishop
                3 => is_valid_bishop_move(board, row, col, target_row, target_col),

                // Knight
                4 => is_valid_knight_move(row, col, target_row, target_col),

                // Queen
                9 => is_valid_queen_move(board, row, col, target_row, target_col),

                // King
                10 => is_valid_king_move(row, col, target_row, target_col),

                // Pawn attacks diagonally
                1 => {
                    let direction: isize = if piece > 0 { -1 } else { 1 };

                    let row_diff = target_row as isize - row as isize;

                    let col_diff = (target_col as isize - col as isize).abs();

                    row_diff == direction && col_diff == 1
                }

                _ => false,
            };

            if attacked {
                return true;
            }
        }
    }

    false
}

pub fn is_in_check(board: &[[i32; 8]; 8], white_king: bool) -> bool {
    let king = if white_king { 10 } else { -10 };

    // Find the king
    for row in 0..8 {
        for col in 0..8 {
            if board[row][col] == king {
                // Check whether the opposing player attacks it
                return is_square_attacked(board, row, col, !white_king);
            }
        }
    }

    // King not found
    true
}

pub fn is_legal_move(
    board: &mut [[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
    rights: &CastlingRights,
) -> bool {
    // Reject coordinates outside the board
    if row >= 8 || col >= 8 || row2 >= 8 || col2 >= 8 {
        return false;
    }
    let piece = board[row][col];

    // Make sure there is a piece selected
    if piece == 0 {
        return false;
    }

    // Check whether this is a castling attempt
    if piece.abs() == 10 && row == row2 && col.abs_diff(col2) == 2 {
        let white_player = piece > 0;

        return is_legal_castle(board, row, col, col2, white_player, rights);
    }

    // First check the movement pattern
    if !is_valid_move(board, row, col, row2, col2) {
        return false;
    }

    // Save the destination square in case of a capture
    let captured_piece = board[row2][col2];

    // Temporarily execute the move
    board[row2][col2] = piece;
    board[row][col] = 0;

    // Determine whether the moving player's king is in check
    let white_king = piece > 0;

    let king_in_check = is_in_check(board, white_king);

    // Undo the simulated move
    board[row][col] = piece;
    board[row2][col2] = captured_piece;

    // Move is legal only if the king is safe
    !king_in_check
}

// Rook movement
pub fn is_valid_rook_move(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
) -> bool {
    // Must move horizontally or vertically
    if row != row2 && col != col2 {
        return false;
    }

    if row == row2 && col == col2 {
        return false;
    }

    path_clear(board, row, col, row2, col2)
}

// Bishop movement
pub fn is_valid_bishop_move(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
) -> bool {
    let row_diff = (row2 as isize - row as isize).abs();
    let col_diff = (col2 as isize - col as isize).abs();

    // Must move diagonally
    if row_diff != col_diff || row_diff == 0 {
        return false;
    }

    path_clear(board, row, col, row2, col2)
}

// Knight movement
pub fn is_valid_knight_move(row: usize, col: usize, row2: usize, col2: usize) -> bool {
    let row_diff = (row2 as isize - row as isize).abs();
    let col_diff = (col2 as isize - col as isize).abs();

    (row_diff == 2 && col_diff == 1) || (row_diff == 1 && col_diff == 2)
}

// Queen movement
pub fn is_valid_queen_move(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
) -> bool {
    is_valid_rook_move(board, row, col, row2, col2)
        || is_valid_bishop_move(board, row, col, row2, col2)
}

// King movement
pub fn is_valid_king_move(row: usize, col: usize, row2: usize, col2: usize) -> bool {
    let row_diff = (row2 as isize - row as isize).abs();
    let col_diff = (col2 as isize - col as isize).abs();

    row_diff <= 1 && col_diff <= 1 && (row_diff != 0 || col_diff != 0)
}

// Pawn movement
pub fn is_valid_pawn_move(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
) -> bool {
    let piece = board[row][col];

    // White moves toward decreasing row numbers.
    // Black moves toward increasing row numbers.
    let direction: isize = if piece > 0 { -1 } else { 1 };

    let starting_row = if piece > 0 { 6 } else { 1 };

    let row_diff = row2 as isize - row as isize;
    let col_diff = (col2 as isize - col as isize).abs();

    let destination = board[row2][col2];

    // Forward movement
    if col_diff == 0 && destination == 0 {
        // Move one square
        if row_diff == direction {
            return true;
        }

        // Move two squares from starting position
        if row == starting_row && row_diff == 2 * direction {
            let intermediate_row = (row as isize + direction) as usize;

            return board[intermediate_row][col] == 0;
        }
    }

    // Diagonal capture
    if col_diff == 1 && row_diff == direction {
        return destination != 0 && (destination > 0) != (piece > 0);
    }

    false
}

// Central function that validates all piece movements
pub fn is_valid_move(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
) -> bool {
    let piece = identify_piece(board, row, col);

    // Cannot move to the same square
    if row == row2 && col == col2 {
        return false;
    }

    // Cannot move onto a friendly piece
    if is_friendly_piece(board, row2, col2, piece) {
        return false;
    }

    // A king cannot be captured as an ordinary piece
    if board[row2][col2].abs() == 10 {
        return false;
    }

    match piece.abs() {
        5 => is_valid_rook_move(board, row, col, row2, col2),

        3 => is_valid_bishop_move(board, row, col, row2, col2),

        4 => is_valid_knight_move(row, col, row2, col2),

        9 => is_valid_queen_move(board, row, col, row2, col2),

        10 => is_valid_king_move(row, col, row2, col2),

        1 => is_valid_pawn_move(board, row, col, row2, col2),

        _ => false,
    }
}

// Executes a validated move
pub fn execute_move(
    board: &mut [[i32; 8]; 8],
    row: usize,
    col: usize,
    row2: usize,
    col2: usize,
    promotion: Option<i32>,
) {
    //validates coords
    if row >= 8 || col >= 8 || row2 >= 8 || col2 >= 8 {
        return;
    }

    //prevent moving empty square
    if board[row][col] == 0 {
        return;
    }
    let piece = board[row][col];

    // Check whether the king is castling
    if piece.abs() == 10 && row == row2 && col.abs_diff(col2) == 2 {
        if col2 == 6 {
            board[row][5] = board[row][7];
            board[row][7] = 0;
        } else if col2 == 2 {
            board[row][3] = board[row][0];
            board[row][0] = 0;
        }
    }

    board[row2][col2] = piece;
    board[row][col] = 0;

    // Handle pawn promotion
    if let Some(promoted_piece) = promotion {
        promote_pawn(board, row2, col2, promoted_piece);
    }
}

pub fn is_legal_castle(
    board: &[[i32; 8]; 8],
    row: usize,
    col: usize,
    col2: usize,
    white_player: bool,
    rights: &CastlingRights,
) -> bool {
    // Determine the king's starting row
    let starting_row = if white_player { 7 } else { 0 };

    // King must be on its original square
    if row != starting_row || col != 4 {
        return false;
    }

    // Verify the correct king is on its starting square
    let expected_king = if white_player { 10 } else { -10 };

    if board[starting_row][4] != expected_king {
        return false;
    }

    // Check whether the king has moved
    let king_moved = if white_player {
        rights.white_king_moved
    } else {
        rights.black_king_moved
    };

    if king_moved {
        return false;
    }

    // Determine castling direction
    let kingside = col2 == 6;
    let queenside = col2 == 2;

    if !kingside && !queenside {
        return false;
    }

    // Check whether the appropriate rook has moved
    let rook_moved = match (white_player, kingside) {
        (true, true) => rights.white_king_rook_moved,
        (true, false) => rights.white_queen_rook_moved,
        (false, true) => rights.black_king_rook_moved,
        (false, false) => rights.black_queen_rook_moved,
    };

    if rook_moved {
        return false;
    }

    // Verify the appropriate rook is present
    let rook_col = if kingside { 7 } else { 0 };
    let expected_rook = if white_player { 5 } else { -5 };

    if board[starting_row][rook_col] != expected_rook {
        return false;
    }

    // Check squares between the king and rook
    let squares_to_check: &[usize] = if kingside { &[5, 6] } else { &[1, 2, 3] };

    for &square in squares_to_check {
        if board[starting_row][square] != 0 {
            return false;
        }
    }

    // King cannot castle out of check
    if is_in_check(board, white_player) {
        return false;
    }

    // King cannot pass through or land on an attacked square
    let transit_col = if kingside { 5 } else { 3 };

    if is_square_attacked(board, starting_row, transit_col, !white_player) {
        return false;
    }

    if is_square_attacked(board, starting_row, col2, !white_player) {
        return false;
    }

    true
}

pub fn update_castling_rights(
    rights: &mut CastlingRights,
    moving_piece: i32,
    row: usize,
    col: usize,
    captured_piece: i32,
    row2: usize,
    col2: usize,
) {
    // Check whether a king moved
    if moving_piece == 10 {
        rights.white_king_moved = true;
    } else if moving_piece == -10 {
        rights.black_king_moved = true;
    }

    // Check whether a rook moved from its original square
    match (moving_piece, row, col) {
        (5, 7, 0) => rights.white_queen_rook_moved = true,
        (5, 7, 7) => rights.white_king_rook_moved = true,
        (-5, 0, 0) => rights.black_queen_rook_moved = true,
        (-5, 0, 7) => rights.black_king_rook_moved = true,
        _ => {}
    }

    // Check whether a rook was captured on its original square
    match (captured_piece, row2, col2) {
        (5, 7, 0) => rights.white_queen_rook_moved = true,
        (5, 7, 7) => rights.white_king_rook_moved = true,
        (-5, 0, 0) => rights.black_queen_rook_moved = true,
        (-5, 0, 7) => rights.black_king_rook_moved = true,
        _ => {}
    }
}

pub fn promote_pawn(board: &mut [[i32; 8]; 8], row: usize, col: usize, promoted_piece: i32) {
    if row >= 8 || col >= 8 {
        return;
    }

    let pawn = board[row][col];

    // Only pawns can be promoted
    if pawn != 1 && pawn != -1 {
        return;
    }

    // Only allow queen, rook, bishop, or knight
    if ![9, 5, 3, 4].contains(&promoted_piece) {
        return;
    }

    let white_player = pawn > 0;

    board[row][col] = if white_player {
        promoted_piece
    } else {
        -promoted_piece
    };
}

#[cfg(test)]
#[path = "moves_tests.rs"]
mod tests;
