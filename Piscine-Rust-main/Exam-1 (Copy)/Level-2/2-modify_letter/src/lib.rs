pub fn remove_letter(s: &str, letter: char) -> String {
    s.replace(letter, "")
}

pub fn remove_letter_insensitive(s : &str, letter : char) -> String {
    remove_letter(&s.to_lowercase(), letter)
}

pub fn swap_letter_case(s: &str, letter: char) -> String {
    s.chars()
        .map(|i| {
            if  i == letter.to_ascii_uppercase(){
                letter.to_ascii_lowercase()
            } else if i == letter.to_ascii_lowercase() {
                letter.to_ascii_uppercase()
            } else {
                i
            }
        })
        .collect()
}