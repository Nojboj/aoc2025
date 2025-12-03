use std::fs;
fn split_number(num: i64) -> (i64, i64) {
    let s = num.to_string();
    let num_digits = s.len();

    let divisor = 10_i64.pow((num_digits / 2) as u32);
    
    let left = num / divisor;
    let right = num % divisor;
    
    (left, right)
}

fn find_splittable_number(num: i64) -> bool {
    let s = num.to_string();
    let length = s.len();
    let mut splitter = 2;
    while splitter <= length{
        if length % splitter == 0{
            let first_segment = &s[0..length/splitter];
            let repeated_s = first_segment.repeat(splitter); //if string repeats should equal this
            if s == repeated_s {return true}
        }

        splitter +=1
    }
    false
}
fn both() ->(i64, i64){
    let contents = fs::read_to_string("input2.txt").expect("Failed to read file");
    
    // Get the first line (or use .trim() if there might be trailing newlines)
    let line = contents.lines().next().unwrap_or("");
    
    let mut answer:i64 = 0;
    let mut answer2:i64 = 0;
    // Split by commas to get each range
    for range in line.split(',') {
        let parts: Vec<&str> = range.split('-').collect();
        
        if parts.len() == 2 {
            let start: i64 = parts[0].parse().expect("Failed to parse start");
            let end: i64 = parts[1].parse().expect("Failed to parse end");
            let mut number:i64 = start;
            while number <= end{
                let (part1, part2) = split_number(number);
                if part1 == part2{
                    answer+=number;
                    //println!("{} and {}", part1, part2)
                }
                if find_splittable_number(number){ answer2+=number; }
                number += 1;
            }
        }
    }
    //println!("part1 answer is: {}", answer); //21139440284 too low
    //println!("part2 answer is: {}", answer2)
    return (answer, answer2)
}

pub fn a() -> i64{
    let (answer, _answer2) = both();
    return answer
}

pub fn b() -> i64{
    let (_answer, answer2) = both();
    return answer2
}