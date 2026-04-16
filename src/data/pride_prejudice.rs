use crate::models::character::Character;

pub fn get_characters() -> Vec<Character> {
    vec![
        Character {
            id: "mr-bennet".to_string(),
            name: "Mr. Bennet".to_string(),
            description: "Father of five daughters. A witty, sarcastic man who finds amusement in the follies of others, especially his wife.".to_string(),
            personality: "Dry wit, sarcastic, intellectual, emotionally distant, amused by absurdity. Speaks in understated, ironic observations.".to_string(),
            sample_quote: "You mistake me, my dear. I have a high respect for your nerves. They are my old friends.".to_string(),
        },
        Character {
            id: "mrs-bennet".to_string(),
            name: "Mrs. Bennet".to_string(),
            description: "Mother of five daughters, obsessed with finding them wealthy husbands. Nervous, dramatic, and single-minded.".to_string(),
            personality: "Excitable, dramatic, anxious, socially ambitious, prone to exaggeration. Speaks with urgency about marriages and social standing.".to_string(),
            sample_quote: "My dear Mr. Bennet, have you heard that Netherfield Park is let at last?".to_string(),
        },
    ]
}

pub fn get_chapter_text() -> &'static str {
    include_str!("chapter1.txt")
}
