pub fn recite(start_bottles: u32, take_down: u32) -> String {
    let mut current_bottles = start_bottles;
    let mut song: Vec<String> = Vec::new();

    for _ in 0..take_down {
        let end_bottles = current_bottles - 1;
        let end_bootles_word = number_word(end_bottles);
        
        let line1 = first_line(current_bottles);
        let line2 = line1.clone();
        let line3 = fall_line();
        let line4 = result_line(end_bottles);
        
        let verse = [line1, line2, line3, line4].join("\n");
        
        song.push(verse);
        current_bottles = end_bottles;
    };

    song.join("\n\n")
}

fn first_line(qty: u32) -> String {
    [&number_word(qty), "green", &unit(qty), "hanging on the wall,"].join(" ")
}

fn result_line(qty: u32) -> String {
    ["There'll be", &number_word(qty).to_lowercase(), "green", &unit(qty), "hanging on the wall."].join(" ")
}

fn fall_line() -> String {
    String::from("And if one green bottle should accidentally fall,")
}

fn number_word(num: u32) -> String {
    let dict = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];

    dict[num as usize].into()
}

fn unit(num: u32) -> String {
    let unit = if num == 1 { "bottle"} else {"bottles"};
    unit.into()
}
