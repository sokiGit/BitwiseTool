use std::fmt;

fn fancy_print_dec(dec: isize) {
    println!("BEGIN ---------------");

    // Decimal
    println!("Dec: {dec}");

    // Hexadecimal
    println!("Hex: {dec:x}");

    // Binary
    println!("Bin: {dec:b}");

    // Octal
    println!("Oct: {dec:o}");

    println!("END -----------------");
}

fn and(a: isize, b: isize) -> isize {
    println!("{a:b} &");
    println!("{b:b} =");
    a & b
}

fn or(a: isize, b: isize) -> isize {
    println!("{a:b} |");
    println!("{b:b} =");
    a | b
}

fn xor(a: isize, b: isize) -> isize {
    println!("{a:b} ^");
    println!("{b:b} =");
    a ^ b
}

fn not(a: isize) -> isize {
    println!("!{a:b} =");
    !a
}

fn l_sh(a: isize, amount: isize) -> isize {
    println!("{a:b} <<");
    println!("{amount:b} =");
    a << amount
}

fn r_sh(a: isize, amount: isize) -> isize {
    println!("{a:b} >>");
    println!("{amount:b} =");
    a >> amount
}

struct IPv4Address {
    octets: [u8; 4],
}

impl IPv4Address {
    fn new(oct_1: u8, oct_2: u8, oct_3: u8, oct_4: u8) -> IPv4Address {
        IPv4Address {
            octets: [oct_1, oct_2, oct_3, oct_4],
        }
    }
    
    fn to_dec(&self) -> u32 {
        let base: u32 = 2;
        self.octets[0] as u32 * base.pow(24) + self.octets[1] as u32 * base.pow(16) + self.octets[2] as u32 * base.pow(8) + self.octets[3] as u32
    }
}

impl fmt::Display for IPv4Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.octets[0], self.octets[1], self.octets[2], self.octets[3]
        )
    }
}

fn get_net_add(add: IPv4Address, mask: IPv4Address) -> IPv4Address {
    IPv4Address::new(
        and(add.octets[0] as isize, mask.octets[0] as isize) as u8,
        and(add.octets[1] as isize, mask.octets[1] as isize) as u8,
        and(add.octets[2] as isize, mask.octets[2] as isize) as u8,
        and(add.octets[3] as isize, mask.octets[3] as isize) as u8,
    )
}

fn parse_ip_add(s: &str) -> Result<IPv4Address, String> {
    let octets = s.split('.').collect::<Vec<&str>>();
    
    if octets.len() != 4 {
        return Err(format!("Incorrect number of separators (.): {}", s));
    }

    let mut num_octets: Vec<u8> = Vec::new();
    
    for octet_str in octets {
        match octet_str.parse::<u8>() {
            Ok(n) => num_octets.push(n),
            Err(_) => return Err("Could not parse octet.".to_owned())
        }
    }
    
    Ok(IPv4Address::new(num_octets[0], num_octets[1], num_octets[2], num_octets[3]))
}

fn dec_to_ip(num: u32) -> IPv4Address {
    let base: isize = 2;
    
    IPv4Address::new(
        (and(num.to_owned() as isize, 0xff000000) / base.pow(24)) as u8,
        (and(num.to_owned() as isize, 0x00ff0000) / base.pow(16)) as u8,
        (and(num.to_owned() as isize, 0x0000ff00) / base.pow(8)) as u8,
        and(num.to_owned() as isize, 0x000000ff) as u8,
    )
}

fn main() {
    fancy_print_dec(100);
    fancy_print_dec(and(5, 7));
    fancy_print_dec(or(5, 7));
    fancy_print_dec(xor(5, 7));
    fancy_print_dec(not(7));
    fancy_print_dec(l_sh(69, 2));
    fancy_print_dec(r_sh(69, 2));

    println!(
        "{:}",
        get_net_add(
            IPv4Address::new(10, 200, 55, 186),
            IPv4Address::new(255, 255, 255, 224)
        )
    );
    
    println!(
        "{:}",
        get_net_add(
            IPv4Address::new(192, 168, 0, 1),
            IPv4Address::new(255, 255, 255, 0)
        )
    );

    println!(
        "{:?}",
        parse_ip_add("127.0.0.1").unwrap().octets
    );

    println!(
        "{:b}",
        IPv4Address::new(192, 168, 1, 10).to_dec()
    );

    println!(
        "{:}",
        dec_to_ip(0x770f05ff)
    );
}
