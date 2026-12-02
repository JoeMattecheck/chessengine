pub fn initialize_board(board: &mut [[i32; 8]; 8]) {
    // Black pieces
    board[0] = [-5, -4, -3, -9, -10, -3, -4, -5];

    // White pieces
    board[7] = [5, 4, 3, 9, 10, 3, 4, 5];

    // Pawns
    for col in 0..8 {
        board[1][col] = -1;
        board[6][col] = 1;
    }
}
