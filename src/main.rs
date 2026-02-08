mod shapes;
use std::{f64::consts::PI, str::FromStr};

use crate::shapes::{Circle, Collidable, Contains, Points, Rect};

fn main() {
    // iterators
    let data = vec![1, 2, 3];
    let mut foo = data.iter().map(|x| x + 1);

    let mut new_vector = vec![];

    while let Some(x) = foo.next() {
        new_vector.push(x);
    }

    println!("items {:?}", new_vector);

    // iterate over a text file
    let file = std::fs::read_to_string("lines").unwrap();

    file.lines()
        .enumerate()
        .filter(|(idx, _)| idx % 2 == 0)
        .skip(2)
        .take(2)
        .for_each(|(_, line)| println!("{}", line));

    // enums
    enum Color {
        Red,
        Green,
        Blue,
        Yellow,
    }

    impl Color {
        fn is_green(&self) -> bool {
            if let Color::Green = self {
                return true;
            }

            return false;
        }
        fn is_green_parts(&self) -> bool {
            match self {
                Color::Red => return false,
                Color::Green => return false,
                Color::Blue => return true,
                Color::Yellow => return true,
            }
        }
    }

    fn print_color(color: Color) {
        match color {
            Color::Red => println!("red"),
            Color::Green => println!("Green"),
            Color::Blue => println!("Blue"),
            Color::Yellow => println!("Yellow"),
        }
    }

    print_color(Color::Green);
    print_color(Color::Red);
    print_color(Color::Blue);
    print_color(Color::Yellow);

    let foo = Color::Green;
    foo.is_green();
    foo.is_green_parts();

    // Enums and subtypes
    struct Custom {
        age: usize,
        name: String,
    }

    enum Item {
        Number(usize),
        String(String),
        MyCustom(Custom),
    }

    fn append(items: &mut Vec<Item>) {
        items.push(Item::String("hello, fem".to_string()));
    }

    let mut items: Vec<Item> = vec![];
    append(&mut items);

    // Options
    fn multiply(num: Vec<usize>, index: usize) -> usize {
        return num.get(index).unwrap_or(&index) * 5;
    }

    //Error Handling
    let file_name = std::env::args()
        .nth(1)
        .expect("the file name to be passed in");

    let file = std::fs::read_to_string(file_name).expect("Unadble to read the file to string");

    file.lines().for_each(|line| {
        if let Ok(value) = line.parse::<usize>() {
            println!("{}", value);
        } else {
            println!("Line not a number");
        }
    });

    // Borrow checker
    // STack vs Heap
    #[derive(Debug)]
    struct Item1 {
        count: usize,
    }

    fn add_one(item: &mut Item1) {
        item.count += 1;
    }
    let mut item = Item1 { count: 1 };

    println!("{:?}", item);
    add_one(&mut item);
    println!("{:?}", item);

    fn print_all(items: &Vec<Item1>) {
        for item in items {
            println!("{:?}", item);
        }
    }

    let mut items = vec![Item1 { count: 1 }];
    // let first  = items.first_mut();
    // println!("{:?}", first);

    // print_all(&items);
    let first = items.get_mut(0);
    let second = items.get_mut(1);

    print_all(&items);

    // Traits

    trait Area {
        fn area(&self) -> f64;
    }

    impl Area for Rect {
        fn area(&self) -> f64 {
            return self.height * self.width;
        }
    }

    impl Area for Circle {
        fn area(&self) -> f64 {
            return self.radius * self.radius * PI;
        }
    }

    /* let rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    }; */

    let rect1 = Rect::default();
    let rect2 = Rect::default();
    let circ1 = Circle {
        x: 0.0,
        y: 0.0,
        radius: 10.0,
    };

    let circ2 = Circle {
        x: 1.5,
        y: 1.5,
        radius: 4.0,
    };

    /* println!("{}", rect.area());
       println!("{}", rect.to_string());
       println!("{}", circ.area());
    */

    rect1.collide(&rect2);
    circ1.collide(&circ2);
    circ1.collide(&rect1);

    enum Shape {
        Circle(Circle),
        Rect(Rect),
    }

    impl FromStr for Shape {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            let (shape, data) = s.split_once(" ").unwrap_or(("", ""));

            match shape {
                "rect" => return Ok(Self::Rect(data.parse()?)),
                "circle" => return Ok(Self::Circle(data.parse()?)),
                _ => return Err(anyhow::anyhow!("bad shape")),
            }
        }
    }

    impl Points for &Shape {
        fn points(&self) -> PointIter {
            match self {
                Shape::Circle(c) => return c.points(),
                Shape::Rect(r) => return r.points(),
            }
        }
    }
    
    impl Contains for &Shape {
        fn contains_point(&self, point: (f64, f64)) -> bool {
            match self {
                Shape::Circle(c) => return c.contains_point(point),
                Shape::Rect(r) => return r.contains_point(point),
            } 
        }
    }

    let shapes = std::fs::read_to_string("shapes")?.lines()
    .filter_map(|x| x.parse::<Shape>().ok())
    .collect::<Vec<_>>();

    let collisions = shapes.iter()
    .skip(1)
    .zip(shapes.iter().take(shapes.len()-1))
    .filter(|(a,b)| a.collide(b))
    .collec::<Vec<_>>();

}
