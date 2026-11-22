use std::io::{ Write };
use std::io;

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}

#[derive(Debug, Clone, Copy)]
struct Game {
    map: Map,
    player: Player,
}

#[derive(Debug, Clone, Copy)]
enum Action {
    Wait,
    Move(Direction),
    Quit
}

#[derive(Debug, Clone, Copy)]
enum DamageResult {
    Damaged { previous: u32, current: u32 },
    Died,
}

#[derive(Debug, Clone, Copy)]
enum MoveResult {
    Moved(Position),
    Blocked(Position),
}

#[derive(Debug, Clone, Copy)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy)]
struct Player {
    position: Position,
    health: u32,
}

#[derive(Debug, Clone, Copy)]
struct Map {
    width: u32,
    height: u32,
}

impl Map {
    fn contains(&self, position: &Position) -> bool {
        !(position.x >= self.width as i32 || position.x < 0 || position.y >= self.height as i32 || position.y < 0)
    }
}

impl Player {
    fn move_in(&mut self, dx: i32, dy: i32) {
        self.position.x += dx;
        self.position.y += dy;
    }

    fn move_by(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.position.y += 1,
            Direction::Down => self.position.y -= 1,
            Direction::Left => self.position.x -= 1,
            Direction::Right => self.position.x += 1
        }
    }

    fn try_move(&mut self, direction: Direction, map: &Map) -> MoveResult {
        let mut current_position = self.position;

        match direction {
            Direction::Up => current_position.y += 1,
            Direction::Down => current_position.y -= 1,
            Direction::Left => current_position.x -= 1,
            Direction::Right => current_position.x += 1
        }

        if !map.contains(&current_position) {
            MoveResult::Blocked(current_position)
        } else {
            self.position = current_position;

            MoveResult::Moved(current_position)
        }
    }

    fn take_damage(&mut self, damage: u32) -> DamageResult {
        if self.health == 0 {
            DamageResult::Died
        } else {
            let previous = self.health;
            self.health = if damage >= self.health { 0 } else { self.health - damage };
            let current = self.health;
            if current == 0 {
                DamageResult::Died
            } else {
                DamageResult::Damaged { previous, current }
            }
        }
    }

    fn is_alive(&self) -> bool {
        self.health > 0
    }

    fn change_position(&mut self, position: &Position) {
        self.position.x = position.x;
        self.position.y = position.y;
    }

    fn apply_action(&mut self, action: Action, map: &Map) -> bool {
        match action {
            Action::Wait => {
                println!("Health: {}\nYou are waiting", self.health);
                true
            },
            Action::Move(direction) => {
                let position = self.try_move(direction, map);
                println!("Moved: {:?}", position);
                true
            },
            Action::Quit => { println!("Quiting..."); std::process::exit(0); },
        }
    }
}

fn start_game() -> Game {
    Game {
        map: Map {
            width: 640,
            height: 480,
        },
        player: Player {
            position: Position {
                x: 0,
                y: 0,
            },
            health: 100,
        }
    }
}

fn mid_enter() {
    println!("Type Enter...");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
}

fn clear_console() {
    println!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();
}

fn get_action() -> Action {
    clear_console();
    let mut input = String::new();

    println!("w/a/s/d - move, q - quit, space - wait");
    println!("Please input the following action: ");

    io::stdin()
        .read_line(&mut input)
        .unwrap();

    match input.trim() {
        "q" => Action::Quit,
        "w" => Action::Move(Direction::Up),
        "s" => Action::Move(Direction::Down),
        "a" => Action::Move(Direction::Left),
        "d" => Action::Move(Direction::Right),
        " " => Action::Wait,
        _ => Action::Wait,
    }

}

fn main() {
    let Game { map, mut player } = start_game();

    loop {
        let action: Action = get_action();
        player.apply_action(action, &map);
        mid_enter();
    }
}