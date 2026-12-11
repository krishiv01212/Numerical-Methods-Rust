/*
f(x) = x^3 - 2x - 5

35 iterations

Bisector method

*/

fn fx(x: f64) -> f64 {
    x.powi(3) - (2.0 * x) - 5.0
}

fn findtwo() -> Vec<f64> {
    let mut counter: f64 = 0.0;
    let mut a = Vec::new();
    let mut neg = 1;
    let mut pos = 1;

    loop {
        let val = fx(counter);
        if neg == 1 && val < 0.0 {
            a.push(counter);
            neg = 0;
        }
        if pos == 1 && val > 0.0 {
            a.push(counter);
            pos = 0;
        }
        if neg == 0 && pos == 0 {
            break;
        }
        counter += 1.0;
    }

    a
}

fn main() {
    let two = findtwo();

    let mut a: f64 = two[0];
    let mut b: f64 = two[1];
    let mut c: f64 = 0.0;
    let mut count = 0;
    for x in 1..36 {
        count += 1;
        c = (a + b) / 2.0;
        println!("iterations No {x} = {c}");
        if fx(c) > 0.0 {
            if fx(a) > 0.0 {
                a = c;
            } else {
                b = c;
            }
        } else {
            if fx(a) < 0.0 {
                a = c;
            } else {
                b = c;
            }
        }
    }
    println!("Root found at c = {:.6} after {} iterations (f(c) = {:.6e})", c, count, fx(c));
}
