use super::*;

    #[test]
    fn rook_moves_horizontally() {
        let board = [[0; 8]; 8];

        assert!(is_valid_rook_move(&board, 4, 2, 4, 6));
    }

    #[test]
    fn rook_moves_vertically() {
        let board = [[0; 8]; 8];

        assert!(is_valid_rook_move(&board, 4, 2, 0, 2));
    }

    #[test]
    fn rook_cannot_move_diagonally() {
        let board = [[0; 8]; 8];

        assert!(!is_valid_rook_move(&board, 4, 2, 6, 4));
    }

    #[test]
    fn rook_cannot_jump_over_pieces() {
        let mut board = [[0; 8]; 8];

        board[4][4] = 1;

        assert!(!is_valid_rook_move(&board, 4, 2, 4, 6));
    }
    #[test]
    fn bishop_moves_diagonally() {
        let board = [[0; 8]; 8];
        assert!(is_valid_bishop_move(&board, 4, 2, 1, 5));
    }

    #[test]
    fn bishop_cannot_move_horizontally() {
        let board = [[0; 8]; 8];
        assert!(!is_valid_bishop_move(&board, 4, 2, 4, 6));
    }

    #[test]
    fn bishop_cannot_move_vertically() {
        let board = [[0; 8]; 8];
        assert!(!is_valid_bishop_move(&board, 4, 2, 0, 2));
    }

    #[test]
    fn bishop_cannot_jump_over_pieces() {
        let mut board = [[0; 8]; 8];
        board[3][3] = 1;

        assert!(!is_valid_bishop_move(&board, 4, 2, 1, 5));
    }
    #[test]
    fn knight_moves_in_l_shape() {
        assert!(is_valid_knight_move(4, 4, 2, 5));
    }

    #[test]
    fn knight_can_jump_over_pieces() {
        // Knight movement validation doesn't depend on board occupancy.
        assert!(is_valid_knight_move(4, 4, 2, 5));
    }

    #[test]
    fn knight_cannot_move_straight() {
        assert!(!is_valid_knight_move(4, 4, 2, 4));
    }

    #[test]
    fn knight_cannot_move_diagonally() {
        assert!(!is_valid_knight_move(4, 4, 3, 5));
    }
    #[test]
    fn queen_moves_horizontally() {
        let board = [[0; 8]; 8];
        assert!(is_valid_queen_move(&board, 4, 2, 4, 6));
    }

    #[test]
    fn queen_moves_diagonally() {
        let board = [[0; 8]; 8];
        assert!(is_valid_queen_move(&board, 4, 2, 1, 5));
    }

    #[test]
    fn queen_cannot_move_like_a_knight() {
        let board = [[0; 8]; 8];
        assert!(!is_valid_queen_move(&board, 4, 4, 2, 5));
    }

    #[test]
    fn queen_cannot_jump_over_pieces() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;

        assert!(!is_valid_queen_move(&board, 4, 2, 4, 6));
    }
    #[test]
    fn king_moves_one_square_horizontally() {
        assert!(is_valid_king_move(4, 4, 4, 5));
    }

    #[test]
    fn king_moves_one_square_diagonally() {
        assert!(is_valid_king_move(4, 4, 3, 5));
    }

    #[test]
    fn king_cannot_move_two_squares() {
        assert!(!is_valid_king_move(4, 4, 4, 6));
    }

    #[test]
    fn king_cannot_move_to_same_square() {
        assert!(!is_valid_king_move(4, 4, 4, 4));
    }
    #[test]
    fn white_pawn_moves_forward_one_square() {
        let mut board = [[0; 8]; 8];
        board[6][4] = 1;

        assert!(is_valid_pawn_move(&board, 6, 4, 5, 4));
    }

    #[test]
    fn black_pawn_moves_forward_one_square() {
        let mut board = [[0; 8]; 8];
        board[1][4] = -1;

        assert!(is_valid_pawn_move(&board, 1, 4, 2, 4));
    }

    #[test]
    fn white_pawn_cannot_move_backward() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;

        assert!(!is_valid_pawn_move(&board, 4, 4, 5, 4));
    }

    #[test]
    fn black_pawn_cannot_move_backward() {
        let mut board = [[0; 8]; 8];
        board[4][4] = -1;

        assert!(!is_valid_pawn_move(&board, 4, 4, 3, 4));
    }
    #[test]
    fn white_pawn_can_move_two_squares_from_start() {
        let mut board = [[0; 8]; 8];
        board[6][4] = 1;

        assert!(is_valid_pawn_move(&board, 6, 4, 4, 4));
    }

    #[test]
    fn black_pawn_can_move_two_squares_from_start() {
        let mut board = [[0; 8]; 8];
        board[1][4] = -1;

        assert!(is_valid_pawn_move(&board, 1, 4, 3, 4));
    }

    #[test]
    fn pawn_cannot_move_two_squares_after_leaving_start() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;

        assert!(!is_valid_pawn_move(&board, 4, 4, 2, 4));
    }

    #[test]
    fn pawn_cannot_move_forward_through_blocked_square() {
        let mut board = [[0; 8]; 8];
        board[6][4] = 1;
        board[5][4] = -1;

        assert!(!is_valid_pawn_move(&board, 6, 4, 4, 4));
    }
    #[test]
    fn white_pawn_can_capture_black_piece_diagonally() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;
        board[3][5] = -3;

        assert!(is_valid_pawn_move(&board, 4, 4, 3, 5));
    }

    #[test]
    fn black_pawn_can_capture_white_piece_diagonally() {
        let mut board = [[0; 8]; 8];
        board[3][4] = -1;
        board[4][5] = 3;

        assert!(is_valid_pawn_move(&board, 3, 4, 4, 5));
    }

    #[test]
    fn pawn_cannot_capture_empty_diagonal_square() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;

        assert!(!is_valid_pawn_move(&board, 4, 4, 3, 5));
    }

    #[test]
    fn pawn_cannot_capture_friendly_piece() {
        let mut board = [[0; 8]; 8];
        board[4][4] = 1;
        board[3][5] = 3;

        assert!(!is_valid_pawn_move(&board, 4, 4, 3, 5));
    }
    #[test]
    fn cannot_capture_friendly_piece() {
        let mut board = [[0; 8]; 8];

        board[4][2] = 5; // White rook
        board[4][5] = 3; // White bishop

        assert!(!is_valid_move(&board, 4, 2, 4, 5));
    }

    #[test]
    fn can_capture_opponent_piece() {
        let mut board = [[0; 8]; 8];

        board[4][2] = 5; // White rook
        board[4][5] = -3; // Black bishop

        assert!(is_valid_move(&board, 4, 2, 4, 5));
    }
    #[test]
    fn cannot_move_empty_square() {
        let mut board = [[0; 8]; 8];

        board[4][2] = 0;

        assert!(!is_valid_move(&board, 4, 2, 4, 5));
    }

    #[test]
    fn cannot_capture_opponent_king() {
        let mut board = [[0; 8]; 8];

        board[4][2] = 5;
        board[4][5] = -10;

        assert!(!is_valid_move(&board, 4, 2, 4, 5));
    }
    #[test]
    fn cannot_move_pinned_piece() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[6][4] = 5; // White rook
        board[0][4] = -5; // Black rook

        let rights = CastlingRights::new();

        assert!(!is_legal_move(&mut board, 6, 4, 6, 5, &rights));
    }

    #[test]
    fn king_cannot_move_into_check() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -5; // Black rook

        let rights = CastlingRights::new();

        assert!(!is_legal_move(&mut board, 7, 4, 6, 4, &rights));
    }
    #[test]
    fn king_can_escape_check() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king at E1
        board[0][4] = -5; // Black rook at E8

        let rights = CastlingRights::new();

        assert!(is_legal_move(&mut board, 7, 4, 7, 3, &rights));
    }
    #[test]
    fn detects_white_king_in_check() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -5; // Black rook

        assert!(is_in_check(&board, true));
    }

    #[test]
    fn detects_black_king_in_check() {
        let mut board = [[0; 8]; 8];

        board[0][4] = -10; // Black king
        board[7][4] = 5; // White rook

        assert!(is_in_check(&board, false));
    }

    #[test]
    fn detects_white_king_not_in_check() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10;
        board[0][0] = -5;

        assert!(!is_in_check(&board, true));
    }

    #[test]
    fn detects_black_king_not_in_check() {
        let mut board = [[0; 8]; 8];

        board[0][4] = -10;
        board[7][0] = 5;

        assert!(!is_in_check(&board, false));
    }
    #[test]
    fn detects_check_from_bishop() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[4][1] = -3; // Black bishop

        assert!(is_in_check(&board, true));
    }

    #[test]
    fn detects_check_from_knight() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[5][5] = -4; // Black knight

        assert!(is_in_check(&board, true));
    }

    #[test]
    fn detects_check_from_queen() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -9; // Black queen

        assert!(is_in_check(&board, true));
    }

    #[test]
    fn detects_check_from_pawn() {
        let mut board = [[0; 8]; 8];

        board[4][4] = 10; // White king
        board[3][3] = -1; // Black pawn

        assert!(is_in_check(&board, true));
    }
    #[test]
    fn detects_back_rank_checkmate() {
        let mut board = [[0; 8]; 8];

        // White king
        board[7][4] = 10;

        // White pawns block the king's escape squares
        board[6][3] = 1;
        board[6][4] = 1;
        board[6][5] = 1;

        // Black rook delivers check
        board[0][4] = -5;

        // Black king
        board[0][0] = -10;

        // Second black rook controls the back rank
        board[7][0] = -5;

        let rights = CastlingRights::new();

        assert!(is_checkmate(&mut board, true, &rights));
    }
    #[test]
    fn detects_stalemate() {
        let mut board = [[0; 8]; 8];

        // White king trapped in the corner
        board[7][7] = 10;

        // Black king
        board[5][6] = -10;

        // Black queen controls the remaining escape squares
        board[6][5] = -9;

        let rights = CastlingRights::new();

        assert!(is_stalemate(&mut board, true, &rights));
    }
    #[test]
    fn white_can_castle_kingside() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][7] = 5; // White kingside rook

        let rights = CastlingRights::new();

        assert!(is_legal_castle(&board, 7, 4, 6, true, &rights));
    }
    #[test]
    fn white_can_castle_queenside() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][0] = 5; // White queenside rook

        let rights = CastlingRights::new();

        assert!(is_legal_castle(&board, 7, 4, 2, true, &rights));
    }
    #[test]
    fn cannot_castle_kingside_when_path_blocked() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][7] = 5; // White rook
        board[7][5] = 3; // White bishop blocking path

        let rights = CastlingRights::new();

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }

    #[test]
    fn cannot_castle_queenside_when_path_blocked() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][0] = 5; // White rook
        board[7][1] = 3; // White bishop blocking path

        let rights = CastlingRights::new();

        assert!(!is_legal_castle(&board, 7, 4, 2, true, &rights));
    }
    #[test]
    fn cannot_castle_after_king_moves() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10;
        board[7][7] = 5;

        let mut rights = CastlingRights::new();
        rights.white_king_moved = true;

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }

    #[test]
    fn cannot_castle_after_rook_moves() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10;
        board[7][7] = 5;

        let mut rights = CastlingRights::new();
        rights.white_king_rook_moved = true;

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }
    #[test]
    fn cannot_castle_while_in_check() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][7] = 5; // White kingside rook
        board[0][4] = -5; // Black rook attacking the king

        let rights = CastlingRights::new();

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }
    #[test]
    fn cannot_castle_through_attacked_square() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][7] = 5; // White rook
        board[0][5] = -5; // Black rook attacking F1

        let rights = CastlingRights::new();

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }
    #[test]
    fn cannot_castle_into_attacked_square() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[7][7] = 5; // White rook
        board[0][6] = -5; // Black rook attacking G1

        let rights = CastlingRights::new();

        assert!(!is_legal_castle(&board, 7, 4, 6, true, &rights));
    }
    #[test]
    fn white_pawn_promotes_to_queen() {
        let mut board = [[0; 8]; 8];

        board[1][4] = 1; // White pawn

        execute_move(&mut board, 1, 4, 0, 4, Some(9));

        assert_eq!(board[0][4], 9);
    }
    #[test]
    fn white_pawn_promotes_to_rook() {
        let mut board = [[0; 8]; 8];
        board[1][4] = 1;

        execute_move(&mut board, 1, 4, 0, 4, Some(5));

        assert_eq!(board[0][4], 5);
    }

    #[test]
    fn white_pawn_promotes_to_bishop() {
        let mut board = [[0; 8]; 8];
        board[1][4] = 1;

        execute_move(&mut board, 1, 4, 0, 4, Some(3));

        assert_eq!(board[0][4], 3);
    }

    #[test]
    fn white_pawn_promotes_to_knight() {
        let mut board = [[0; 8]; 8];
        board[1][4] = 1;

        execute_move(&mut board, 1, 4, 0, 4, Some(4));

        assert_eq!(board[0][4], 4);
    }

    #[test]
    fn capturing_white_kingside_rook_removes_castling_right() {
        let mut rights = CastlingRights::new();

        // Black bishop captures white's kingside rook
        update_castling_rights(
            &mut rights,
            -3, // Black bishop
            2,
            6,
            5, // Captured white rook
            7,
            7,
        );

        assert!(rights.white_king_rook_moved);
        assert!(!rights.white_queen_rook_moved);
    }
    #[test]
    fn capturing_black_queenside_rook_removes_castling_right() {
        let mut rights = CastlingRights::new();

        // White bishop captures black's queenside rook
        update_castling_rights(
            &mut rights,
            3, // White bishop
            5,
            1,
            -5, // Captured black rook
            0,
            0,
        );

        assert!(rights.black_queen_rook_moved);
        assert!(!rights.black_king_rook_moved);
    }
    #[test]
    fn legal_move_check_preserves_board() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -10; // Black king
        board[6][0] = 1; // White pawn

        let original_board = board;
        let rights = CastlingRights::new();

        let result = is_legal_move(&mut board, 6, 0, 5, 0, &rights);

        assert!(result);
        assert_eq!(board, original_board);
    }
    #[test]
    fn illegal_move_check_preserves_board() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -10; // Black king
        board[6][4] = 1; // White pawn

        let original_board = board;
        let rights = CastlingRights::new();

        let result = is_legal_move(&mut board, 6, 4, 6, 5, &rights);

        assert!(!result);
        assert_eq!(board, original_board);
    }
    #[test]
    fn queen_delivers_checkmate() {
        let mut board = [[0; 8]; 8];

        board[0][0] = -10; // Black king
        board[1][1] = 9; // White queen
        board[2][2] = 10; // White king

        let rights = CastlingRights::new();

        assert!(is_checkmate(&mut board, false, &rights));
    }
    #[test]
    fn rook_delivers_checkmate() {
        let mut board = [[0; 8]; 8];

        board[0][0] = -10; // Black king
        board[0][7] = 5; // White rook
        board[1][1] = 10; // White king

        let rights = CastlingRights::new();

        assert!(is_checkmate(&mut board, false, &rights));
    }
    #[test]
    fn stalemate_with_queen_and_king() {
        let mut board = [[0; 8]; 8];

        board[0][0] = -10; // Black king
        board[2][1] = 9; // White queen
        board[2][2] = 10; // White king

        let rights = CastlingRights::new();

        assert!(is_stalemate(&mut board, false, &rights));
    }
    #[test]
    fn out_of_bounds_coordinates_are_rejected() {
        let mut board = [[0; 8]; 8];

        board[7][4] = 10; // White king
        board[0][4] = -10; // Black king
        board[6][0] = 1; // White pawn

        let rights = CastlingRights::new();

        // Invalid starting row
        assert!(!is_legal_move(&mut board, 8, 0, 5, 0, &rights));

        // Invalid starting column
        assert!(!is_legal_move(&mut board, 6, 8, 5, 0, &rights));

        // Invalid destination row
        assert!(!is_legal_move(&mut board, 6, 0, 8, 0, &rights));

        // Invalid destination column
        assert!(!is_legal_move(&mut board, 6, 0, 5, 8, &rights));
    }
    #[test]
    fn black_pawn_promotes_to_queen() {
        let mut board = [[0; 8]; 8];
        board[7][4] = -1;

        promote_pawn(&mut board, 7, 4, 9);

        assert_eq!(board[7][4], -9);
    }

    #[test]
    fn black_pawn_promotes_to_rook() {
        let mut board = [[0; 8]; 8];
        board[7][4] = -1;

        promote_pawn(&mut board, 7, 4, 5);

        assert_eq!(board[7][4], -5);
    }

    #[test]
    fn black_pawn_promotes_to_bishop() {
        let mut board = [[0; 8]; 8];
        board[7][4] = -1;

        promote_pawn(&mut board, 7, 4, 3);

        assert_eq!(board[7][4], -3);
    }

    #[test]
    fn black_pawn_promotes_to_knight() {
        let mut board = [[0; 8]; 8];
        board[7][4] = -1;

        promote_pawn(&mut board, 7, 4, 4);

        assert_eq!(board[7][4], -4);
    }
    #[test]
    fn promotion_rejects_non_pawn() {
        let mut board = [[0; 8]; 8];
        board[7][4] = 10; // White king

        promote_pawn(&mut board, 7, 4, 9);

        assert_eq!(board[7][4], 10);
    }

    #[test]
    fn promotion_rejects_invalid_piece() {
        let mut board = [[0; 8]; 8];
        board[0][4] = 1; // White pawn

        promote_pawn(&mut board, 0, 4, 10);

        assert_eq!(board[0][4], 1);
    }

    #[test]
    fn promotion_rejects_out_of_bounds_coordinates() {
        let mut board = [[0; 8]; 8];

        promote_pawn(&mut board, 8, 4, 9);
        promote_pawn(&mut board, 4, 8, 9);

        // The board should remain unchanged.
        assert_eq!(board, [[0; 8]; 8]);
    }
    #[test]
    fn execute_move_rejects_out_of_bounds_coordinates() {
        let mut board = [[0; 8]; 8];
        board[6][0] = 1;

        let original_board = board;

        execute_move(&mut board, 8, 0, 5, 0, None);
        execute_move(&mut board, 6, 0, 8, 0, None);
        execute_move(&mut board, 6, 8, 5, 0, None);
        execute_move(&mut board, 6, 0, 5, 8, None);

        assert_eq!(board, original_board);
    }

    #[test]
    fn execute_move_rejects_empty_starting_square() {
        let mut board = [[0; 8]; 8];
        board[6][0] = 1;

        let original_board = board;

        execute_move(&mut board, 5, 0, 4, 0, None);

        assert_eq!(board, original_board);
    }

    #[test]
    fn execute_move_moves_piece_to_destination() {
        let mut board = [[0; 8]; 8];
        board[6][0] = 1;

        execute_move(&mut board, 6, 0, 5, 0, None);

        assert_eq!(board[6][0], 0);
        assert_eq!(board[5][0], 1);
    }
