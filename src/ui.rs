use crate::game::{Game, GameStatus};
use eframe::egui;

pub struct ChessApp {
    game: Game,
    selected_square: Option<(usize, usize)>,
    legal_moves: Vec<(usize, usize)>,
    pending_promotion: Option<(usize, usize, usize, usize)>,
}

impl ChessApp {
    pub fn new() -> Self {
        Self {
            game: Game::new(),
            selected_square: None,
            legal_moves: Vec::new(),
            pending_promotion: None,
        }
    }

    // Calculate all legal destinations for a selected piece
    fn calculate_legal_moves(&mut self, row: usize, col: usize) {
        self.legal_moves.clear();

        for row2 in 0..8 {
            for col2 in 0..8 {
                if crate::moves::is_legal_move(
                    &mut self.game.board,
                    row,
                    col,
                    row2,
                    col2,
                    &self.game.castling_rights,
                ) {
                    self.legal_moves.push((row2, col2));
                }
            }
        }
    }

    // Execute a pawn promotion
    fn finish_promotion(
        &mut self,
        row: usize,
        col: usize,
        row2: usize,
        col2: usize,
        promotion: i32,
    ) {
        if self.game.make_move(row, col, row2, col2, Some(promotion)) {
            self.pending_promotion = None;
        }
    }
}

impl eframe::App for ChessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rust Chess");

            // New Game button
            if ui.button("New Game").clicked() {
                self.game = Game::new();
                self.selected_square = None;
                self.legal_moves.clear();
                self.pending_promotion = None;
            }

            ui.add_space(10.0);

            // Display game status
            let status = self.game.get_status();

            match status {
                GameStatus::Ongoing => {
                    let player = if self.game.white_turn {
                        "White"
                    } else {
                        "Black"
                    };

                    ui.label(format!("{}'s Turn", player));
                }

                GameStatus::Check => {
                    let player = if self.game.white_turn {
                        "White"
                    } else {
                        "Black"
                    };

                    ui.colored_label(
                        egui::Color32::YELLOW,
                        format!("Check! {}'s King is under attack!", player),
                    );
                }

                GameStatus::Checkmate => {
                    let winner = if self.game.white_turn {
                        "Black"
                    } else {
                        "White"
                    };

                    ui.colored_label(egui::Color32::RED, format!("Checkmate! {} Wins!", winner));
                }

                GameStatus::Stalemate => {
                    ui.colored_label(egui::Color32::YELLOW, "Stalemate! The game is a draw.");
                }
            }

            ui.add_space(10.0);

            // Chessboard
            egui::Grid::new("chessboard")
                .spacing([0.0, 0.0])
                .show(ui, |ui| {
                    for row in 0..8 {
                        // Rank labels on the left
                        ui.add_sized([20.0, 55.0], egui::Label::new(format!("{}", 8 - row)));

                        for col in 0..8 {
                            let piece = self.game.board[row][col];

                            let is_selected = self.selected_square == Some((row, col));

                            let is_legal_destination = self.legal_moves.contains(&(row, col));

                            let is_capture = is_legal_destination && piece != 0;

                            // Determine square color
                            let square_color = if is_selected {
                                egui::Color32::YELLOW
                            } else if is_capture {
                                egui::Color32::from_rgb(200, 80, 80)
                            } else if is_legal_destination {
                                egui::Color32::from_rgb(120, 180, 120)
                            } else if (row + col) % 2 == 0 {
                                egui::Color32::from_rgb(240, 217, 181)
                            } else {
                                egui::Color32::from_rgb(181, 136, 99)
                            };

                            // Convert piece codes to Unicode chess pieces
                            let piece_text = match piece {
                                10 => "♔",
                                9 => "♕",
                                5 => "♖",
                                4 => "♘",
                                3 => "♗",
                                1 => "♙",
                                -10 => "♚",
                                -9 => "♛",
                                -5 => "♜",
                                -4 => "♞",
                                -3 => "♝",
                                -1 => "♟",
                                _ => "",
                            };

                            let button =
                                egui::Button::new(egui::RichText::new(piece_text).size(36.0))
                                    .fill(square_color)
                                    .min_size(egui::vec2(55.0, 55.0));

                            let response = ui.add(button);

                            // Handle square clicks
                            if response.clicked()
                                && !matches!(
                                    self.game.get_status(),
                                    GameStatus::Checkmate | GameStatus::Stalemate
                                )
                                && self.pending_promotion.is_none()
                            {
                                if let Some((selected_row, selected_col)) = self.selected_square {
                                    // Deselect same square
                                    if selected_row == row && selected_col == col {
                                        self.selected_square = None;
                                        self.legal_moves.clear();
                                    }
                                    // Check whether this move requires promotion
                                    else if (self.game.board[selected_row][selected_col] == 1
                                        && row == 0)
                                        || (self.game.board[selected_row][selected_col] == -1
                                            && row == 7)
                                    {
                                        self.pending_promotion =
                                            Some((selected_row, selected_col, row, col));

                                        self.selected_square = None;
                                        self.legal_moves.clear();
                                    }
                                    // Attempt normal move
                                    else if self.game.make_move(
                                        selected_row,
                                        selected_col,
                                        row,
                                        col,
                                        None,
                                    ) {
                                        self.selected_square = None;
                                        self.legal_moves.clear();
                                    }
                                    // Switch selection to another friendly piece
                                    else if piece != 0 {
                                        let is_white_piece = piece > 0;

                                        if is_white_piece == self.game.white_turn {
                                            self.selected_square = Some((row, col));
                                            self.calculate_legal_moves(row, col);
                                        }
                                    }
                                } else if piece != 0 {
                                    let is_white_piece = piece > 0;

                                    if is_white_piece == self.game.white_turn {
                                        self.selected_square = Some((row, col));
                                        self.calculate_legal_moves(row, col);
                                    }
                                }
                            }
                        }

                        ui.end_row();
                    }

                    // File labels at the bottom
                    ui.label("");

                    for col in 0..8 {
                        let file = (b'A' + col as u8) as char;

                        ui.add_sized([55.0, 20.0], egui::Label::new(file.to_string()));
                    }

                    ui.end_row();
                });
        });

        // Pawn promotion window
        if let Some((row, col, row2, col2)) = self.pending_promotion {
            egui::Window::new("Pawn Promotion")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Choose a piece:");

                    ui.horizontal(|ui| {
                        if ui.button("Queen").clicked() {
                            self.finish_promotion(row, col, row2, col2, 9);
                        }

                        if ui.button("Rook").clicked() {
                            self.finish_promotion(row, col, row2, col2, 5);
                        }

                        if ui.button("Bishop").clicked() {
                            self.finish_promotion(row, col, row2, col2, 3);
                        }

                        if ui.button("Knight").clicked() {
                            self.finish_promotion(row, col, row2, col2, 4);
                        }
                    });
                });
        }
    }
}
