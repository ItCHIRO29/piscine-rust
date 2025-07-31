use std::collections::HashMap;

pub fn word_frequency_counter<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut map = HashMap::new();
    for klma in words {
        *map.entry(*klma).or_insert(0) += 1;
    }
    map
}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    let mut counter = 0;
    for e in frequency_count.values() {
        if *e == 1 {
            counter += 1;
        }
    }
    counter
}
