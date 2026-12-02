# Rust Chess Application

## Project Description

This project is a desktop chess application developed using the Rust programming language and the `egui` graphical user interface framework. The application allows two players to play chess on the same computer through an interactive graphical chessboard.

The application includes a chess engine that enforces the rules of chess and validates player moves. It supports standard chess functionality, including legal piece movement, check, checkmate, stalemate, castling, and pawn promotion.

The project was developed to explore Rust and apply programming concepts such as modular design, ownership, borrowing, and automated testing.

## System Requirements

- A supported operating system (Windows, Linux, or macOS). (Only tested on Windows but according to documentation it should work on Linux and macOS) 
- Rust toolchain supporting the Rust 2024 edition.
- Cargo package manager.
- A graphics environment capable of running desktop applications.

## Required Software

The following software is required to build and run the project:

- **Rust:** The Rust programming language and toolchain.
- **Cargo:** Rust's package manager and build system. Cargo is included when installing Rust.
- **Git:** Used to clone the project repository.

You can install Rust and Cargo from the official website:

https://www.rust-lang.org/tools/install

To verify that Rust and Cargo are installed, run the following commands in a terminal:

rustc --version
cargo --version

## Dependencies

The project uses the following primary dependency:

- **eframe (0.31.0):** Provides the framework for creating and running the desktop graphical user interface using `egui`.

Cargo automatically downloads and manages the required dependencies when the project is built. No additional manual dependency installation is necessary.

## Setup Instructions

1. Clone the GitHub repository:

   git clone YOUR_GITHUB_REPOSITORY_LINK

2. Navigate to the project directory:

   cd chessengine

3. Build the project and download its dependencies:

   cargo build

## How to Run the Project

Once the setup is complete, run the application using:

cargo run

This command compiles and launches the chess application.

##IMPORTANT##
I was using wsl while developing the backend however for a reason I still don't know the UI will crash if you run it from wsl
To fix this I located my project in powershell:

cd chessengine

Then executed:

cargo run


## Running Tests

The project includes automated tests for the chess engine and its functionality.
Most tests are located in moves_tests.rs the few that are not are in games.rs

To execute the test suite, run:

cargo test

The tests cover chess movement rules, legal and illegal moves, check detection, checkmate, stalemate, castling, pawn promotion, and other game scenarios.

## GitHub Repository

https://github.com/JoeMattecheck/chessengine
