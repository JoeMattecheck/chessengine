use crate::moves::CastlingRights;

pub struct Game {
    pub board: [[i32; 8]; 8],
    pub white_turn: bool,
    pub turn: u32,
    pub castling_rights: CastlingRights,
}

pub enum GameStatus {
    Ongoing,
    Check,
    Checkmate,
    Stalemate,
}

impl Game {
    pub fn new() -> Self {
        let mut board = [[0; 8]; 8];

        crate::board::initialize_board(&mut board);

        Self {
            board,
            white_turn: true,
            turn: 1,
            castling_rights: CastlingRights::new(),
        }
    }
    pub fn switch_turn(&mut self) {
        self.white_turn = !self.white_turn;

        // Increment turn count after Black finishes
        if self.white_turn {
            self.turn += 1;
        }
    }
    pub fn get_status(&mut self) -> GameStatus {
        if crate::moves::is_checkmate(&mut self.board, self.white_turn, &self.castling_rights) {
            return GameStatus::Checkmate;
        }

        if crate::moves::is_stalemate(&mut self.board, self.white_turn, &self.castling_rights) {
            return GameStatus::Stalemate;
        }

        if crate::moves::is_in_check(&self.board, self.white_turn) {
            return GameStatus::Check;
        }

        GameStatus::Ongoing
    }
    pub fn make_move(
        &mut self,
        row: usize,
        col: usize,
        row2: usize,
        col2: usize,
        promotion: Option<i32>,
    ) -> bool {
        // Validate coordinates before accessing the board
        if row >= 8 || col >= 8 || row2 >= 8 || col2 >= 8 {
            return false;
        }

        let moving_piece = self.board[row][col];

        // Determine whether this move requires promotion
        let requires_promotion =
            (moving_piece == 1 && row2 == 0) || (moving_piece == -1 && row2 == 7);

        // Require a valid promotion choice
        if requires_promotion {
            if !matches!(promotion, Some(9 | 5 | 3 | 4)) {
                return false;
            }
        }

        // Check whether the move is legal
        if !crate::moves::is_legal_move(
            &mut self.board,
            row,
            col,
            row2,
            col2,
            &self.castling_rights,
        ) {
            return false;
        }

        let captured_piece = self.board[row2][col2];

        // Update castling rights
        crate::moves::update_castling_rights(
            &mut self.castling_rights,
            moving_piece,
            row,
            col,
            captured_piece,
            row2,
            col2,
        );

        // Execute the move
        crate::moves::execute_move(&mut self.board, row, col, row2, col2, promotion);

        self.switch_turn();

        true
    }
}

//Tests cases
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_initializes_correctly() {
        let game = Game::new();

        assert!(game.white_turn);
        assert_eq!(game.turn, 1);

        // Verify starting board
        assert_eq!(game.board[7][4], 10); // White king
        assert_eq!(game.board[0][4], -10); // Black king

        // Verify starting pawns
        assert_eq!(game.board[6][0], 1);
        assert_eq!(game.board[1][0], -1);
    }

    #[test]
    fn switch_turn_changes_player() {
        let mut game = Game::new();

        game.switch_turn();

        assert!(!game.white_turn);
    }

    #[test]
    fn turn_counter_increments_after_black_moves() {
        let mut game = Game::new();

        game.switch_turn(); // White -> Black
        assert_eq!(game.turn, 1);

        game.switch_turn(); // Black -> White
        assert_eq!(game.turn, 2);
    }

    #[test]
    fn initial_game_status_is_ongoing() {
        let mut game = Game::new();

        assert!(matches!(game.get_status(), GameStatus::Ongoing));
    }
    #[test]
    fn make_move_executes_legal_move() {
        let mut game = Game::new();

        let success = game.make_move(6, 4, 4, 4, None);

        assert!(success);
        assert_eq!(game.board[6][4], 0);
        assert_eq!(game.board[4][4], 1);
    }

    #[test]
    fn make_move_rejects_illegal_move() {
        let mut game = Game::new();

        let original_board = game.board;

        let success = game.make_move(6, 4, 3, 4, None);

        assert!(!success);
        assert_eq!(game.board, original_board);
    }

    #[test]
    fn make_move_switches_turn() {
        let mut game = Game::new();

        game.make_move(6, 4, 4, 4, None);

        assert!(!game.white_turn);
    }

    #[test]
    fn failed_move_does_not_switch_turn() {
        let mut game = Game::new();

        game.make_move(6, 4, 3, 4, None);

        assert!(game.white_turn);
    }
    #[test]
    fn game_status_detects_check() {
        let mut game = Game::new();

        // Clear the board
        game.board = [[0; 8]; 8];

        // Place kings and a black rook
        game.board[7][4] = 10; // White king
        game.board[0][0] = -10; // Black king
        game.board[5][4] = -5; // Black rook

        assert!(matches!(game.get_status(), GameStatus::Check));
    }
    #[test]
    fn game_status_detects_checkmate() {
        let mut game = Game::new();

        game.board = [[0; 8]; 8];

        // Black king in the corner
        game.board[0][0] = -10;

        // White king protects the queen
        game.board[2][2] = 10;
        game.board[1][1] = 9;

        // Black to move
        game.white_turn = false;

        assert!(matches!(game.get_status(), GameStatus::Checkmate));
    }
    #[test]
    fn game_status_detects_stalemate() {
        let mut game = Game::new();

        game.board = [[0; 8]; 8];

        // Black king in the corner
        game.board[0][0] = -10;

        // White king and queen restrict black's movement
        game.board[2][2] = 10;
        game.board[1][2] = 9;

        // Black to move
        game.white_turn = false;

        assert!(matches!(game.get_status(), GameStatus::Stalemate));
    }
    #[test]
    fn promotion_requires_piece_choice() {
        let mut game = Game::new();

        game.board = [[0; 8]; 8];
        game.board[7][4] = 10;
        game.board[0][4] = -10;
        game.board[1][0] = 1;

        let success = game.make_move(1, 0, 0, 0, None);

        assert!(!success);
        assert_eq!(game.board[1][0], 1);
        assert!(game.white_turn);
    }

    #[test]
    fn promotion_rejects_invalid_piece() {
        let mut game = Game::new();

        game.board = [[0; 8]; 8];
        game.board[7][4] = 10;
        game.board[0][4] = -10;
        game.board[1][0] = 1;

        let success = game.make_move(1, 0, 0, 0, Some(10));

        assert!(!success);
        assert_eq!(game.board[1][0], 1);
        assert!(game.white_turn);
    }
}
