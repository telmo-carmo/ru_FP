using Rust in a Functional Programming way

    let strings = vec!["10", "abc", "20", "xyz"];
    // .parse::<i32>() returns a Result, which we convert to an Option using .ok()
    // flat_map automatically strips away the Some() and skips None
    let numbers: Vec<i32> = strings
        .into_iter()
        .flat_map(|s| s.parse::<i32>().ok())
        .collect();

