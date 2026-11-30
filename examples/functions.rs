fn main() {
    let a = String::from("A");
    println!("main {}", a);

    // a 변수에 대한 소유권이 take 함수로 이동되어서 컴파일 에러 발생
    // take(a);
    // println!("main {}", a);

    // a변수의 소유권을 주지 않고 빌려주기만 함.
    take_borrow(&a);
    // 그래서 main 함수에서 다시 a를 사용할 수 있음
    println!("main {}", a);

    // shout 함수에 a 소유권을 넘김
    let a = shout(a);
    println!("shout {}", a);

    let mut b = String::from("B");
    println!("main {}", b);

    // shout_in_place 에는 b에 대한 소유권을 넘기지 않고 빌려주되 쓰기 가능하게 빌려줌
    // shout_in_place 는 b를 빌려서 !!!를 붙임
    shout_in_place(&mut b);
    println!("shout_in_place {}", b);
}

fn _take(s: String) {
    println!("take {}", s);
    // take 함수가 끝날때 s에 힙메모리를 정리함. 메모리 해제
}

fn take_borrow(s: &str) {
    println!("take_borrow {}", s);
}

fn shout(mut s: String) -> String {
    // 힙 메모리 복제는 안할 거 같은데? s가 가르키는 힙메모리에 더 추가 될듯?
    println!("ptr={:p} len={} cap={}", s.as_ptr(), s.len(), s.capacity());
    s.push_str("!!!");
    println!("ptr={:p} len={} cap={}", s.as_ptr(), s.len(), s.capacity());
    // 이것도 복제안하고 그냥 다시 소유권을 호출한 곳으로 넘겨주지 않을까?
    s
}

fn shout_in_place(s: &mut String) {
    s.push_str("!!!");
}
