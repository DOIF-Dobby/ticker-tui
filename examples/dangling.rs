fn main() {
    // let sentence = String::from("hello rust world");
    // // word는 sentence의 힙 바이트 중 앞의 5바이트(hello)를 가리킨다.
    // // 그리고 sentence는 main 스코프에서 살아 있다.
    // let word = first_word(&sentence);
    //
    // println!("{}", word);

    // let x = String::from("apple");
    // let y = String::from("banana");
    // println!("{}", longer(&x, &y));

    // let x = String::from("apple");
    // let result;
    // {
    //     let y = String::from("banana");
    //     // 여기서 에러 남.
    //     // y에서 에러남. y는 스코프가 끝나면 사라진다.
    //     // 그런데 스코프 끝나고 result를 print 하면 y는 이미 해제된 녀석이기때문이다.
    //     result = longer(&x, &y);
    // }
    // println!("{}", result);
}

fn _make() -> String {
    String::from("hello")
}

fn _first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn _longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
