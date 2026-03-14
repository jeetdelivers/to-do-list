use std::fs::{OpenOptions, read_to_string};
use std::env::args;
use std::io::{ Write};

fn main() {
    let args: Vec<String> = args().collect();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open("todo.txt").unwrap();
    println!("{:?}",f);
    let content = read_to_string("todo.txt").unwrap();
    match &args[1] {
        a if a == "add" => {
            if content.find(&args[2]) == None {
                let _ = f.write_fmt(format_args!("{} | false\n", &args[2]));
            } else {
                println!("Task already exists")
            }
        }
        l if l == "list" => {
            println!("{}",content);
        }
        r if r == "remove" => {
            let mut x =content.lines().collect::<Vec<&str>>();
            x.retain(|line| {
                line.split("|").next().unwrap_or("").trim() != args[2].as_str()
            });
            drop(f);
            let mut f = OpenOptions::new()
                .write(true)
                .truncate(true)
                .open("todo.txt").unwrap();
            let mut collect = x.join("\n");
            if !collect.is_empty() {
                collect.push('\n');
            }
    
            f.write_all(collect.as_bytes()).unwrap();
        }
        u if u == "update" => {
            if content.find(&args[2]) == None {
                println!("No such task exists.")
            } else {
                let update = {
                    content.lines().collect::<Vec<&str>>().iter()
                        .map( |line:&&str|  {
                            if line.split("|").collect::<Vec<&str>>()[0].trim() == args[2] {
                                format!("{} | true", args[2])
                            } else {
                                format!("{line}")
                            }
                        }).collect::<Vec<String>>()
                };
                drop(f);
                let mut f = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .truncate(true)
                    .open("todo.txt").unwrap();
                let collect = update.join("\n");

                f.write_all(collect.as_bytes()).unwrap();
                println!("{}",read_to_string("todo.txt").unwrap());
                println!("Task: {} complete!!", args[2])
            }
        }
        _ => ()
    }
}
