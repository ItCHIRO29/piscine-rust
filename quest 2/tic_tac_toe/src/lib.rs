//that was too much to write it all over again, so I coppied it tbh
//(it's 100% my code)
pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    if vertical('X', table) || horizontal('X', table) || diagonals('X', table) {
        return "player X won".to_string();
    }
    if vertical('O', table) || horizontal('O', table) || diagonals('O', table) {
        return "player O won".to_string();
    }
    return "tie".to_string();
}

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    (table[0][0] == player && table[1][1] == player && table[2][2] == player)
        || (table[0][2] == player && table[1][1] == player && table[2][0] == player)
}

pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    (table[0][0] == player && table[0][1] == player && table[0][2] == player)
        || (table[1][0] == player && table[1][1] == player && table[1][2] == player)
        || (table[2][0] == player && table[2][1] == player && table[2][2] == player)
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    (table[0][0] == player && table[1][0] == player && table[2][0] == player)
        || (table[0][1] == player && table[1][1] == player && table[2][1] == player)
        || (table[0][2] == player && table[1][2] == player && table[2][2] == player)
}

// fn main() {
//     println!(
//         "{}",
//         tic_tac_toe([['O', 'X', 'O'], ['O', 'P', 'X'], ['X', '#', 'X']])
//     );
//     // tie
//     println!(
//         "{}",
//         tic_tac_toe([['X', 'O', 'O'], ['X', 'O', 'O'], ['#', 'O', 'X']])
//     );
//     // player O won

//     let diag = [['O', 'O', 'X'], ['O', 'X', 'O'], ['X', '#', 'X']];

//     println!("{}", tic_tac_toe(diag));
//     // player X won
// }
