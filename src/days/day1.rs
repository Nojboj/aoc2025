use std::fs;

pub fn a() -> i32{
    //Read entire file and split into lines
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");
    
    let lines: Vec<&str> = contents.lines().collect();
    let mut state: i32 = 50;
    let mut counter: i32 = 0;

    // Now you can use the lines
    for line in &lines {
        let letter = &line[0..1];  // First character
        let number_str = &line[1..];
        let number: i32 = number_str.parse().expect("Failed to parse number");

        if letter == "R"{
            state += number;
        }
        else if letter == "L" {
            state -= number;
        }

        while state < 0{
            state = state + 100;
        }
        while state > 99{
            state = state - 100;
        }
        if state == 0 {
            counter +=1;
        }

        //println!("{}", "state is now:"); 
        //println!("{}", state);
        //println!("{}", "counter is now:"); 
        //println!("{}", counter);

    }
    //println!("{}", "counter is now finished:");
    //println!("{}", counter); //7829 is too high, 6706 is too high
    return counter
}
// part 2
pub fn b() -> i32{
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");
    
    let lines: Vec<&str> = contents.lines().collect();
    let mut state: i32 = 50;
    let mut counter: i32 = 0;
    for line in &lines {
        let letter = &line[0..1];  // First character
        let number_str = &line[1..];
        let mut number: i32 = number_str.parse().expect("Failed to parse number");

        while number > 0{
            if letter == "R"{
                state = state + 1;
            }
            else {
                state = state - 1;
            }
            number -= 1;

            if state < 0{
                state = 99
            }
            else if state > 99{
                state = 0
            }

            if state == 0{
                counter += 1
            }
        }
    }
    //println!("{} {}", "counter is now finished:", counter); //7829 is too high, 6706 is too high 5583 too low, 6695 it is
    return counter
}