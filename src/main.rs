

mod driver;
mod moves;

/*Function that contains all user input validation and error handling*/
fn select_piece(board: &[[i32; 8]; 8], owner: bool)->(usize,usize) {

    println!("Select a piece:");

    let mut position = driver::grab_piece();
    let (mut row, mut col) = driver::convert_string(&position);

    while !driver::valid_piece(board, row, col, owner) {
        println!("Please select another piece:");
        position = driver::grab_piece();
        (row, col) = driver::convert_string(&position);
    }
    (row, col)
}

/*Function that handles piece movement logic */
fn move_piece(board: &[[i32; 8]; 8], row: usize, col: usize){
    println!("Select where to move piece: ");

    let mut position = driver::grab_piece();
    let (mut row2, mut col2) = driver::convert_string(&position);
    println!("Initial Positon Row:{} Col:{}", row,col);
    println!("Final Positon Row:{} Col:{}", row2,col2);
}

fn main(){

    let mut board: [[i32; 8];8] = [[0; 8]; 8]; //creates 2D filled with 0's
    driver::initializeboard(&mut board); //initializes game board and fills it w/ pieces

    let mut white_turn: bool = true;  //keeps track of whose turn it is
    let mut turn = 1;     //keeps track of turn number

    //loops through turn order until game is done
   while turn < 4 {
    println!("Turn {}", turn);

    if white_turn {
        println!("White's Turn");
    } else {
        println!("Black's Turn");
    }

    let (row, col) = select_piece(&board, white_turn);

    move_piece(&mut board, row, col);

    white_turn = !white_turn;

    if white_turn {
        turn += 1;
    }
}
    

}