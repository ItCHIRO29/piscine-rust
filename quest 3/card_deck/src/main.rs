use card_deck::*;

fn main() {
    let your_card = Card {
        rank: Rank::random(),
        suit: Suit::random(),
    };
    // let your_card = Card {
    //     rank: Rank::Ace,
    //     suit: Suit::Spade,
    // };
    println!("Your card is {:?}", &your_card);

    if winner_card(&your_card) {
        println!("You are the winner!");
    }
}
