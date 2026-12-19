use std::io::{Write, stdout};

use crossterm::{
    cursor,
    event::{Event, KeyCode, KeyEvent, KeyModifiers, read},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, enable_raw_mode},
};
use rand::{Rng, RngExt, rngs::SmallRng};

#[derive(Clone, Default)]
struct Map<R: Rng>([[u8; 4]; 4], usize, R);

impl<R: Rng> Map<R> {
    fn write(&self) -> std::io::Result<()> {
        let (x, mut y) = calc_pos(0.5, 0.5, 22, 8)?;
        queue!(
            stdout(),
            ResetColor,
            cursor::MoveTo(x, y),
            Print(format!("SCORE {:16}", self.1)),
            cursor::MoveTo(x, y + 2),
            Print("+--------------------+")
        )?;
        y += 3;
        for i in self.0 {
            queue!(stdout(), cursor::MoveTo(x, y), Print("|"))?;
            for j in i {
                let color = match j {
                    0 => {
                        queue!(stdout(), Print("    ."))?;
                        continue;
                    }
                    1 => Color::Grey,
                    2 => Color::Yellow,
                    3 => Color::Red,
                    4 => Color::DarkGreen,
                    5 => Color::Green,
                    _ => Color::Blue,
                };
                queue!(
                    stdout(),
                    SetForegroundColor(color),
                    Print(format!("{:5}", 1 << j)),
                    ResetColor
                )?;
            }
            queue!(stdout(), Print("|"))?;
            y += 1;
        }
        queue!(
            stdout(),
            cursor::MoveTo(x, y),
            SetForegroundColor(Color::Reset),
            Print("+--------------------+")
        )
    }

    fn right(&mut self) -> bool {
        self.0.iter_mut().for_each(|x| x.reverse());
        let changed = self.left();
        self.0.iter_mut().for_each(|x| x.reverse());
        changed
    }

    fn transpose(&mut self) {
        for y in 0..4 {
            for x in 0..y {
                let (a, b) = self.0.split_at_mut(y);
                std::mem::swap(&mut a[x][y], &mut b[0][x]);
            }
        }
    }

    fn up(&mut self) -> bool {
        self.transpose();
        let changed = self.left();
        self.transpose();
        changed
    }

    fn down(&mut self) -> bool {
        self.transpose();
        let changed = self.right();
        self.transpose();
        changed
    }

    fn left(&mut self) -> bool {
        let mut changed = false;
        for row in &mut self.0 {
            let mut values = row.iter().copied().filter(|&v| v != 0).peekable();
            let mut result = [0; 4];

            let mut i = 0;
            while let Some(v) = values.next() {
                if values.next_if_eq(&v).is_some() {
                    result[i] = v + 1;
                    self.1 += 1 << v;
                } else {
                    result[i] = v;
                }
                i += 1;
            }

            changed |= *row != result;
            *row = result;
        }
        changed
    }

    fn new_num(&mut self) {
        let mut empties: Vec<&mut u8> = self
            .0
            .iter_mut()
            .flat_map(|i| i.iter_mut().filter(|&&mut x| x == 0))
            .collect();
        let i = self.2.random_range(..empties.len());
        let selected = empties.swap_remove(i);
        *selected = if self.2.random_bool(0.9) { 1 } else { 2 };
    }
}

#[derive(Default)]
struct State<R: Rng> {
    map: Map<R>,
    history: Vec<Map<R>>,
}

fn calc_pos(x: f64, y: f64, text_w: u16, text_h: u16) -> std::io::Result<(u16, u16)> {
    let (w, h) = terminal::size()?;
    let x = ((w as f64 * x) as i32 - text_w as i32 / 2)
        .clamp(0, w.saturating_sub(text_w as u16) as i32) as u16;
    let y = ((h as f64 * y) as i32 - text_h as i32 / 2)
        .clamp(0, h.saturating_sub(text_h as u16) as i32) as u16;
    Ok((x, y))
}

fn refresh(state: &State<impl Rng>) -> std::io::Result<()> {
    queue!(stdout(), cursor::MoveDown(1))?;
    state.map.write()?;
    stdout().flush()
}

fn step(state: &mut State<impl Rng + Clone>) -> std::io::Result<bool> {
    state.map.new_num();
    refresh(state)?;
    loop {
        match read()? {
            Event::Key(KeyEvent {
                code,
                modifiers: KeyModifiers::CONTROL,
                ..
            }) => match code {
                KeyCode::Char('c') => return Ok(false),
                KeyCode::Char('z') if state.history.len() > 1 => {
                    state.history.pop();
                    state.map = state.history.last().unwrap().clone();
                    return Ok(true);
                }
                _ => continue,
            },
            Event::Key(KeyEvent { code, .. }) => match code {
                KeyCode::Char('w') | KeyCode::Up if state.map.up() => break,
                KeyCode::Char('a') | KeyCode::Left if state.map.left() => break,
                KeyCode::Char('s') | KeyCode::Down if state.map.down() => break,
                KeyCode::Char('d') | KeyCode::Right if state.map.right() => break,
                _ => continue,
            },
            Event::Resize(_, _) => refresh(state)?,
            _ => continue,
        }
    }
    state.history.push(state.map.clone());
    Ok(true)
}

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    execute!(
        stdout(),
        terminal::Clear(terminal::ClearType::All),
        cursor::Hide,
    )?;
    let mut state: State<SmallRng> = State {
        map: Map([[0; 4]; 4], 0, rand::make_rng()),
        history: Vec::new(),
    };
    state.history.push(state.map.clone());
    while step(&mut state)? {}
    execute!(
        stdout(),
        cursor::MoveTo(0, 0),
        terminal::Clear(terminal::ClearType::All),
    )?;
    Ok(())
}
