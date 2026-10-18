use std::io;

pub fn initializeboard(matrix: &mut [[i32;8];8]) //sets 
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
    grab_piece();
}

fn printboard(matrix: &mut [[i32;8];8]) //prints the board with symbols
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

fn grab_piece()->String{
    println!("Please enter some text:");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line"); 
        
    let trimmed_input = input.trim();
    println!("You typed: {}", trimmed_input);
}
