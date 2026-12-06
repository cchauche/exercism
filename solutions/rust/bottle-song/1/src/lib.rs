

pub fn recite(start_bottles: u32, take_down: u32) -> String {
    let dict = ["no", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];
    let mut current_bottles = start_bottles;
    let mut result: Vec<String> = Vec::new();

    for _ in 0..take_down {
        let current_bottles_word = dict[current_bottles as usize];
        let end_bootles_word = dict[(current_bottles - 1) as usize];
        let start_unit = if current_bottles == 1 { "bottle"} else {"bottles"};
        let end_units = if current_bottles - 1 == 1 {"bottle"} else {"bottles"};
        
        let line1 = String::from(current_bottles_word) + 
            &(vec!(" green ", start_unit, " hanging on the wall,").join(""));
        let line2 = line1.clone();
        let line3 = String::from("And if one green bottle should accidentally fall,");
        let line4 = String::from("There'll be ") +
            &(String::from(end_bootles_word).to_lowercase()) + 
            " green " + 
            end_units + 
            " hanging on the wall.";
        let verse = vec![line1, line2, line3, line4].join("\n");
        result.push(verse);
        current_bottles -= 1;
    };

    // dbg!(&result);
    let joined = result.join("\n\n");
    // println!("{}", joined);
    joined
}
