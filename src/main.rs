
mod driver;


fn main(){

    let mut board: [[i32; 8];8] = [[0; 8]; 8]; //creates board filled with 0's
    driver::initializeboard(&mut board);
    
}