fn find_jolta(s:&String) -> i64{ //returns index
    let mut ind1 = 0;

    let mut digit1: i64 = 0;
    let mut digit2: i64 = 0;


    //1
    for (i, ch) in s.chars().enumerate() {
        let new_dig = ch.to_digit(10).unwrap() as i64;
        if new_dig > digit1 && i != s.len() - 1{
            digit1 = new_dig;
            ind1 = i;
        }
    }

    
    for ch in s.chars().skip(ind1+1) {
        let new_dig = ch.to_digit(10).unwrap() as i64;
        if new_dig > digit2{
            digit2 = new_dig;
        }
}
    
    return digit1 * 10 + digit2
}

fn find_joltb(s:&String) -> i128{ //returns index
    let mut ind1 = 0;
    let mut ind2 = 1;
    let mut ind3 = 2;
    let mut ind4 = 3;
    let mut ind5 = 4;
    let mut ind6 = 5;
    let mut ind7 = 6;
    let mut ind8 = 7;
    let mut ind9 = 8;
    let mut ind10 = 9;
    let mut ind11 = 10;

    let mut digit1:  i128 = 0;
    let mut digit2:  i128 = 0;
    let mut digit3:  i128 = 0;
    let mut digit4:  i128 = 0;
    let mut digit5:  i128 = 0;
    let mut digit6:  i128 = 0;
    let mut digit7:  i128 = 0;
    let mut digit8:  i128 = 0;
    let mut digit9:  i128 = 0;
    let mut digit10: i128 = 0;
    let mut digit11: i128 = 0;
    let mut digit12: i128 = 0;

    //1
    for (i, ch) in s.chars().enumerate() {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit1 && i <s.len() - 11{
            digit1 = new_dig;
            ind1 = i;
        }
    }

    //2
    for (i, ch) in s.chars().enumerate().skip(ind1+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit2 && i < s.len() - 10{
            digit2 = new_dig;
            ind2 = i;
        }
    }

    //3
    for (i, ch) in s.chars().enumerate().skip(ind2+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit3 && i < s.len() - 9{
            digit3 = new_dig;
            ind3 = i;
        }
    }

    //4
    for (i, ch) in s.chars().enumerate().skip(ind3+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit4 && i < s.len() - 8{
            digit4 = new_dig;
            ind4 = i;
        }
    }
    //5
    for (i, ch) in s.chars().enumerate().skip(ind4+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit5 && i < s.len() - 7{
            digit5 = new_dig;
            ind5 = i;
        }
    }
    //6
    for (i, ch) in s.chars().enumerate().skip(ind5+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit6 && i < s.len() - 6{
            digit6 = new_dig;
            ind6 = i;
        }
    }
    //7
    for (i, ch) in s.chars().enumerate().skip(ind6+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit7 && i < s.len() - 5{
            digit7 = new_dig;
            ind7 = i;
        }
    }
    //8
    for (i, ch) in s.chars().enumerate().skip(ind7+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit8 && i < s.len() - 4{
            digit8 = new_dig;
            ind8 = i;
        }
    }
    //9
    for (i, ch) in s.chars().enumerate().skip(ind8+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit9 && i < s.len() - 3{
            digit9 = new_dig;
            ind9 = i;
        }
    }
    //10
    for (i, ch) in s.chars().enumerate().skip(ind9+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit10 && i < s.len() - 2{
            digit10 = new_dig;
            ind10 = i;
        }
    }
    //11
    for (i, ch) in s.chars().enumerate().skip(ind10+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit11 && i < s.len() - 1{
            digit11 = new_dig;
            ind11 = i;
        }
    }
    //12
    for ch in s.chars().skip(ind11+1) {
        let new_dig = ch.to_digit(10).unwrap() as i128;
        if new_dig > digit12{
            digit12 = new_dig;
        }
}
    
    return digit1 * 100000000000 + digit2 * 10000000000 + digit3 * 1000000000 + digit4 * 100000000 + digit5 * 10000000 + digit6 * 1000000 + digit7 * 100000 + digit8 * 10000 + digit9 * 1000 + digit10 * 100 + digit11 * 10 + digit12 
}

pub fn a() -> i32 {

    use std::fs;


    let contents = fs::read_to_string("input3.txt").expect("Failed to read file");
    
    let numbers: Vec<String> = contents.lines()
        .map(|line| line.trim().to_string())
        .collect();
    
    let mut joltage = 0;

    for num in &numbers {
        joltage += find_jolta(num);
    }
    return joltage as i32;
}

pub fn b() -> i128 {

    use std::fs;


    let contents = fs::read_to_string("input3.txt").expect("Failed to read file");
    
    let numbers: Vec<String> = contents.lines()
        .map(|line| line.trim().to_string())
        .collect();
    
    let mut joltage = 0;

    for num in &numbers {
        joltage += find_joltb(num);
        //println!("{}", find_joltb(num))
    }
    return joltage as i128;
}