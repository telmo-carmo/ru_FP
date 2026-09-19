/*


fn main() {
    vec![20.0, 21.0, 22.0, 23.0]
        .pipe(process_functional) // Pass the whole vec into the fn
        .tap(|res| println!("Saved {} pairs", res.len()));
}


*/
use itertools::Itertools; // Provides tuples() and more
use tap::prelude::*; // Provides .tap() and .pipe()

fn process_functional(data: Vec<f64>) -> Vec<(f64, f64)> {
    data.into_iter()
        // 1. Filter outliers
        .filter(|&temp| temp > -50.0 && temp < 150.0)
        // 2. Tap: Peek at the collection without stopping the flow
        .collect::<Vec<_>>()
        .tap(|v| println!("-- LOG: Valid readings count: {}", v.len()))
        .into_iter()
        // 3. Transform (Celsius to Fahrenheit)
        .map(|c| c * 1.8 + 32.0)
        // 4. Use itertools to group into tuples of 2
        .tuples::<(f64, f64)>()
        .collect()
}

fn main() {
    let raw_readings = vec![22.0, 25.5, 999.9, 18.2, -100.0, 21.0, 19.5, 23.4];

    let processed = process_functional(raw_readings.clone());

    println!("Final Paired Fahrenheit Readings:");
    // for (a, b) in processed {
    //     println!("  Pair: ({:.1}°, {:.1}°)", a, b);
    // }
    processed
        .iter()
        .for_each(|(a, b)| println!("  Pair: ({:.1}°, {:.1}°)", a, b));

    let expanded: Vec<f64> = raw_readings
        .into_iter()
        .take(4)
        .flat_map(|x| vec![x, x * 2.0])
        .collect();

    println!("Flattened: {:?}", expanded);

    let names = vec!["Alice", "Bob", "Charlie"];
    let scores = vec![85, 92, 78];

    // itertools::zip takes any IntoIterator directly but std::iter::zip is also available
    for (name, score) in std::iter::zip(&names, &scores) {
        println!("{} scored {}", name, score);
    }

    
}
