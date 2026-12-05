use std::fs;
use std::collections::HashMap;

// part 1
fn main() {
    let contents =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let mut ans = 0;

    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut curr_color = 'r';
    
    for color in contents.chars() {
        let mut curr_rainbow = rainbow.clone();
        let ind;

        // shift the rainbow so that the current letter is always the first one in the rainbow list
        let shifter = rainbow.iter().position(|&x| x == curr_color).expect("color not in rainbow :(");

        curr_rainbow.rotate_left(shifter);

        // if its the same letter (eg: r -> r), then always add 6 bc that's the distance to the next same letter
        if color == curr_rainbow[0] {
            ind = 6;
        } else {
            ind = curr_rainbow.iter()
                .position(|&x| x == color)
                .expect("color not in rainbow");
        }

        ans += ind;
        curr_color = color;
    }

    println!("{}", ans);
}

fn part2() {
    let contents =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let mut color_map = HashMap::new();
    for color in contents.chars() {
        let curr = color_map.entry(color).or_insert(0);
        *curr += 1;
    }

    let mut ans = 0;

    let mut curr_rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut curr_color = 'r';    

    while !color_map.is_empty() {
        let ind;

        // if we're done with r, then switch the color to the next farthest color
        if !color_map.contains_key(&'r'){
            for color in curr_rainbow.iter().rev() {
                if color_map.contains_key(color) {
                    curr_color = *color;
                    break
                }
            }
        }

        // if we aren't on r, then shift the rainbow so the current color is 'first'
        if curr_color != 'r' {
            ind = curr_rainbow.iter()
            .position(|&x| x == curr_color)
            .expect("color not in rainbow");

            // add the distance from curr color to next color to the answer, 
            // as that's how much we needed to jump from current to the next color
            ans += ind;

            curr_rainbow.rotate_left(ind);
        } else {
            // account for the fact that r -> r is 6
            ans += 6;
        }

        // count the number of times we loop
        // subtract 1 bc the first jump from curr color -> new color is already accounted for in the ans += ind
        let full_color_loops = (color_map[&curr_color] - 1) * 6;
        ans += full_color_loops;

        color_map.remove(&curr_color);
    }
    println!("{}", ans);
}