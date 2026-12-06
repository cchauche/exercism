pub fn recite(mut start_bottles: u32, take_down: u32) -> String {
    let mut song: Vec<String> = Vec::new();

    for _ in 0..take_down {
        
        let line1 = first_line(start_bottles);
        let line2 = line1.clone();
        let line3 = fall_line();
        start_bottles -= 1;
        let line4 = result_line(start_bottles);
        
        let verse = [line1, line2, line3, line4].join("\n");
        song.push(verse);
    };

    song.join("\n\n")
}

fn first_line(qty: u32) -> String {
    format!("{} green {} hanging on the wall,", num_to_string(qty), unit(qty))
}

fn result_line(qty: u32) -> String {
    format!(
        "There'll be {} green {} hanging on the wall.", 
        num_to_string(qty).to_lowercase(), 
        unit(qty)
    )
}

fn fall_line() -> String {
    "And if one green bottle should accidentally fall,".to_string()
}

fn num_to_string(num: u32) -> String {
    match num {
        0 => "No",
        1 => "One",
        2 => "Two",
        3 => "Three",
        4 => "Four",
        5 => "Five",
        6 => "Six",
        7 => "Seven",
        8 => "Eight",
        9 => "Nine",
        10 => "Ten",
        _ => panic!("Unrecognized number: {}", num)
    }.into()
}

fn unit(num: u32) -> String {
    let unit = if num == 1 { "bottle"} else {"bottles"};
    unit.into()
}
