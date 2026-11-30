fn main() {
    let r = String::from("R");
    let r1 = &r;
    let r2 = &r;

    println!("r={}", r);
    println!("r1={}", r1);
    println!("r2={}", r2);

    let mut m = String::from("M");
    println!("m={}", m);

    let m1 = &mut m;
    m1.push_str("1");

    // 이건 불가능. m1이 쓰이는 코드가 이후에 있으니깐
    // 만약 이게 된다고 하면 m1이랑 m2랑 동시에 변경하는 꼴이되서?
    // let m2 = &mut m;

    println!("m1={}", m1);

    // 이건 가능
    let mut mr = String::from("MR");
    // 먼저 mr를 빌려서
    let mr1 = &mr;
    // print 함
    println!("mr1={}", mr1);

    // mr을 가변으로 빌려서
    let mr2 = &mut mr;
    // 문자열을 추가하고
    mr2.push_str("2");
    // 찍는건 가능
    println!("mr2={}", mr2);

    let mrmr = String::from("MRMR");
    let mrmr1 = &mrmr;
    // 이건 불가능. mrmr1은 mrmr의 값을 불변으로 빌려왔으니깐
    // let mrmr2 = &mut mrmr;

    // 여기서 mrmr1은 "MRMR"임을 보장해야되는데, 이 줄보다 먼저 mrmr을 가변으로 빌리면 안되니깐?
    println!("mrmr1={}", mrmr1);
}
