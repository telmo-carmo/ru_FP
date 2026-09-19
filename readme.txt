using Rust in a Functional Programming way

    let strings = vec!["10", "abc", "20", "xyz"];
    // .parse::<i32>() returns a Result, which we convert to an Option using .ok()
    // flat_map automatically strips away the Some() and skips None
    let numbers: Vec<i32> = strings
        .into_iter()
        .flat_map(|s| s.parse::<i32>().ok())
        .collect();

=======

# Functional Programming in RUST

IBM Tech Con 2026 https://www.ibm.com/events/event/widget/ibm/l2ma0vmb/ibm-catalog?tab.day=20260317

---

use itertools::zip;

let mut result: Vec<(i32, char)> = Vec::new();

for (a, b) in zip( &[1, 2, 3, 4, 5], &['a', 'b', 'c']) {
    result.push((*a, *b));
}
assert_eq!(result, vec![(1, 'a'),(2, 'b'),(3, 'c')]);

// .zip_eq  Zips two iterators but panics if they are not of the same length.
let data = [1, 2, 3, 4, 5];
for (a, b) in zip_eq(&data[..data.len() - 1], &data[1..]) {

let mut result:Vec<i32> = Vec::new();
for element in itertools::chain(&[1, 2, 3], &[4]) {
    result.push(*element);
}
assert_eq!(result, vec![1, 2, 3, 4]);

use itertools::join;
assert_eq!(join(&[1, 2, 3], ", "), "1, 2, 3");

assert_eq!( itertools::fold(&[1., 2., 3.], 0., |a, &b| f32::max(a, b)),   3.);
------
use tap::prelude::*;

fn main() {
    let result = "  hello world  "
        // tap: Log the initial state without changing the value
        .tap(|s| println!("Original: '{:?}'", s))
        
        // pipe: Transform the value (trim whitespace)
        .pipe(|s| s.trim())
        
        // tap_mut: Perform a side effect that requires mutation
        // tap_mut returns the original value, even if the closure mutated it
        .pipe(String::from) // Convert to String so we can mutate
        .tap_mut(|s| s.make_ascii_uppercase())
        
        // pipe: Transform the final value into its length
        .pipe(|s| s.len());

    assert_eq!(result, 11);
    println!("Final length: {}", result);
    
    let numbers = vec![1, 2, 3, 4, 5];
    let string_vec: Vec<String> = numbers
        // 1. Pipe the vector into an iterator
        .pipe(|v| v.into_iter())
        // 2. Map: Double the value
        .map(|n| n * 2)
        // Use tap to log the doubled values before they become strings
        // We use .tap() on each item in the map or on the collection
        .map(|n| n.tap(|val| println!("Doubled value: {}", val)))
        // 3. Map: Convert to String
        .map(|n| n.to_string())
        // 4. Collect back into a Vec
        .collect();
}


