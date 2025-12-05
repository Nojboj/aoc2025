pub static INPUT: &str = include_str!("../../input4.txt");

pub fn a(input: &str) -> i32 {
    let grid: Vec<Vec<char>> = input.lines()
        .map(|line| line.chars().collect())
        .collect();
    let mut accessable = 0;
    

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let mut neighbors = 0;
        
            if let Some(row_vec) = grid.get(row){
                if let Some(&ch) = row_vec.get(col) {
                    if ch != '@' {continue}
                }
            }
            if row > 0{
                if let Some(row_vec) = grid.get(row-1){
                    if let Some(&ch) = row_vec.get(col) {
                        if ch == '@' {neighbors+=1}
                    }
                }
                if let Some(row_vec) = grid.get(row-1){
                    if let Some(&ch) = row_vec.get(col+1) {
                        if ch == '@' {neighbors+=1}
                    }
                }
                if let Some(row_vec) = grid.get(row-1){
                    if col > 0{
                        if let Some(&ch) = row_vec.get(col-1) {
                            if ch == '@' {neighbors+=1}
                        }
                    }
                    
                }
            }
            if let Some(row_vec) = grid.get(row){
                if let Some(&ch) = row_vec.get(col+1) {
                    if ch == '@' {neighbors+=1}
                }
            }
            if let Some(row_vec) = grid.get(row){
                if col > 0{
                    if let Some(&ch) = row_vec.get(col-1) {
                        if ch == '@' {neighbors+=1}
                    }
                }
            }
            if let Some(row_vec) = grid.get(row+1){
                if let Some(&ch) = row_vec.get(col) {
                    if ch == '@' {neighbors+=1}
                }
            }
            if let Some(row_vec) = grid.get(row+1){
                if let Some(&ch) = row_vec.get(col+1) {
                    if ch == '@' {neighbors+=1}
                }
            }
            if let Some(row_vec) = grid.get(row+1){
                if col > 0{
                    if let Some(&ch) = row_vec.get(col-1) {
                        if ch == '@' {neighbors+=1}
                    }
                }
            }

            if neighbors < 4 {accessable += 1}
        }
    }
    //println!("{}", accessable);
    return accessable
}

pub fn b(input: &str) -> i32 {
    let mut grid: Vec<Vec<char>> = input.lines()
        .map(|line| line.chars().collect())
        .collect();
    let mut accessable = 0;
    let mut accessable_prev = -1;

    while accessable != accessable_prev{
        accessable_prev = accessable;
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let mut neighbors = 0;
            
                if let Some(row_vec) = grid.get(row){
                    if let Some(&ch) = row_vec.get(col) {
                        if ch != '@' {continue}
                    }
                }
                if row > 0{
                    if let Some(row_vec) = grid.get(row-1){
                        if let Some(&ch) = row_vec.get(col) {
                            if ch == '@' {neighbors+=1}
                        }
                    }
                    if let Some(row_vec) = grid.get(row-1){
                        if let Some(&ch) = row_vec.get(col+1) {
                            if ch == '@' {neighbors+=1}
                        }
                    }
                    if let Some(row_vec) = grid.get(row-1){
                        if col > 0{
                            if let Some(&ch) = row_vec.get(col-1) {
                                if ch == '@' {neighbors+=1}
                            }
                        }

                    }
                }
                if let Some(row_vec) = grid.get(row){
                    if let Some(&ch) = row_vec.get(col+1) {
                        if ch == '@' {neighbors+=1}
                    }
                }
                if let Some(row_vec) = grid.get(row){
                    if col > 0{
                        if let Some(&ch) = row_vec.get(col-1) {
                            if ch == '@' {neighbors+=1}
                        }
                    }
                }
                if let Some(row_vec) = grid.get(row+1){
                    if let Some(&ch) = row_vec.get(col) {
                        if ch == '@' {neighbors+=1}
                    }
                }
                if let Some(row_vec) = grid.get(row+1){
                    if let Some(&ch) = row_vec.get(col+1) {
                        if ch == '@' {neighbors+=1}
                    }
                }
                if let Some(row_vec) = grid.get(row+1){
                    if col > 0{
                        if let Some(&ch) = row_vec.get(col-1) {
                            if ch == '@' {neighbors+=1}
                        }
                    }
                }

                if neighbors < 4 {
                    accessable += 1;
                    grid[row][col] = '.';

                }
            }
        }
        
    }
    //println!("{}", accessable);
    return accessable
}