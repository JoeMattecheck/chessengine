use std:: io;

/*This files contains user input validation and handles piece selection logic
It also has some helper functions */


//sets pieces before move 1
pub fn initializeboard(matrix: &mut [[i32;8];8]) 
{
    //place kings
    matrix[0][4] = -10;
    matrix[7][4] = 10;

    //place queens
    matrix[0][3] = -9;
    matrix[7][3] = 9;

    //place rooks
    matrix[0][0] = -5;
    matrix[0][7] = -5;
    matrix[7][0] = 5;
    matrix[7][7] = 5;

    //place bishops
    matrix[0][2] = -3;
    matrix[0][5] = -3;
    matrix[7][2] = 3;
    matrix[7][5] = 3;

    //place knights
    matrix[0][1] = -4;
    matrix[0][6] = -4;
    matrix[7][1] = 4;
    matrix[7][6] = 4;  
    

    //prints board and places pawns
    for col in 0..8{
        matrix[6][col] = 1;
        matrix[1][col] = -1;
    }
    printboard(matrix);
}

//prints the board with symbols
pub fn printboard(matrix: &mut [[i32;8];8]) 
{ 
      for row in 0..8{
        print!(" {} |", 8 - row); //row number

        for col in 0..8{
            let symbol = match matrix[row][col] {
                10 => '♔',   //white pieces
                9 => '♕',
                5 => '♖',
                4 => '♘',
                3 => '♗',
                1 => '♙',

                -10 => '♚',   //black pieces
                -9 => '♛',
                -5 => '♜',
                -4 => '♞',
                -3 => '♝',
                -1 => '♟',
            
                _ => ' ', // For empty or unrecognized values
            };

            print!(" {symbol} |");
            }
            println!();
            println!("   ---------------------------------");
        }   
        println!("     A   B   C   D   E   F   G   H")
       
}


 //takes user input until it recieves valid input
pub fn grab_piece() -> String {      
    loop {

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let trimmed_input = input.trim().to_string();

        if valid_string(&trimmed_input) {
            return trimmed_input;
        }

        println!("Invalid input. Expected ([a-h] or [A-H])[1-8]");
    }
}

//validates user input
fn valid_string(position: &str)-> bool{          
        let chars: Vec<char> = position.chars().collect();

    if chars.len() != 2 {
        return false;
    }

    else if !('a'..='h').contains(&chars[0]) && !('A'..='H').contains(&chars[0]) {
        return false;
    }

    else if !('1'..='8').contains(&chars[1]) {
        return false;
    }
    else{
        convert_string(position);
        return true;
    }
} 

//converts input into array indices
pub fn convert_string(position: &str) -> (usize, usize) {   
    let chars: Vec<char> = position.chars().collect();

    let col = (chars[0].to_ascii_lowercase() as u8 - b'a') as usize;
    let row = (b'8' - chars[1] as u8) as usize;

    (row, col)
}

//check's if postion selected has a piece and that piece is owned by that color
pub fn valid_piece(board: &[[i32; 8]; 8], row: usize, col: usize, owner: bool) -> bool {

    if is_empty(board, row, col) {
        println!("No piece in that position");
        return false;
    }

    if !is_owner(board, row, col, owner) {
        println!("That piece belongs to the other player");
        return false;
    }

    println!("Piece selected. Where would you like to move it?");
    true
}

//helper function that checks if postion is empty
pub fn is_empty(board: &[[i32; 8]; 8], row: usize, col: usize)->bool{
    if board[row][col] == 0{
        return true;
    }
    else {
        return false;
    }
}

//helper function that checks ownership of piece i.e. white can only move white pieces
pub fn is_owner(board: &[[i32; 8]; 8], row: usize, col: usize, owner: bool) -> bool {
    (board[row][col] > 0) == owner && board[row][col] != 0
}

