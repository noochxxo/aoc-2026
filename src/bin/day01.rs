use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT)); 
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    
    for line in input.lines() {
        if let Ok(id) = line.trim().parse::<u64>() {
            *counts.entry(id).or_default() += 1;
        }
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    ranked.iter().take(3).map(|(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        if let Ok(id) = line.trim().parse::<u64>() {
            *counts.entry(id).or_default() += 1;
        }
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(_id, count)| count);

    ranked.into_iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod test {
    use super::*;
    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
