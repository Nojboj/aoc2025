pub static INPUT: &str = include_str!("../../input5.txt");

struct Pair {
    left: i64,
    right: i64,
}

struct ParsedData {
    pairs: Vec<Pair>,
    numbers: Vec<i64>,
}

fn parse_file(input: &str) -> ParsedData {
    let mut pairs = Vec::new();
    let mut numbers = Vec::new();
    let mut in_second_section = false;
    
    for line in input.lines() {
        let trimmed = line.trim();
        
        if trimmed.is_empty() {
            in_second_section = true;
            continue;
        }
        
        if !in_second_section {
            if let Some((left, right)) = trimmed.split_once('-') {
                if let (Ok(l), Ok(r)) = (left.parse(), right.parse()) {
                    pairs.push(Pair { left: l, right: r });
                }
            }
        } else {
            if let Ok(num) = trimmed.parse() {
                numbers.push(num);
            }
        }
    }
    
    ParsedData { pairs, numbers }
}

pub fn a(input: &str) -> i32 {
    let mut answer = 0;
    let data = parse_file(&input);
    for num in &data.numbers{
        for pair in &data.pairs{
            if num > &pair.left && num < &pair.right{
                answer += 1;
                break;
            }
        }
    }
    return answer //995 too high
}

//use std::collections::HashSet;
pub fn b(input: &str) -> i64 {
    let data = parse_file(&input);
    /*let mut fresh_ids = HashSet::new();
    for pair in &data.pairs{
        let mut num = pair.left;
        while num <= pair.right{
            if fresh_ids.insert(num){println!("added {}", num)} //will take years to finish
            num +=1;
        }
        //answer += pair.right - pair.left + 1; //does not solve overlapping id's
        println!("toodles");
        }
        return fresh_ids.len() as i64
*/
    let mut ranges: Vec<(i64, i64)> = data.pairs.iter()
        .map(|p| (p.left as i64, p.right as i64))
        .collect();
    ranges.sort_by_key(|r| r.0);
    
    let mut merged = Vec::new();
    for (start, end) in ranges {
        if merged.is_empty() {
            merged.push((start, end));
        } else {
            let last_idx = merged.len() - 1;
            let (last_start, last_end) = merged[last_idx];
            
            // Check if ranges overlap or touch
            if start <= last_end + 1 {
                // Merge: extend the end if needed
                merged[last_idx] = (last_start, last_end.max(end));
            } else {
                // No overlap, add as new range
                merged.push((start, end));
            }
        }
    }
    let mut answer: i64 = 0;
    for (start, end) in merged {
        answer += end - start + 1;
    }
    
    answer
}