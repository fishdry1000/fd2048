use std::io::{Stdout, Write, stdout};

use crossterm::{
    cursor::{Hide, MoveTo},
    event::{Event, KeyCode, KeyEvent, KeyModifiers, read},
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, enable_raw_mode},
};
use rand::{Rng, RngExt, rngs::SmallRng};

#[derive(Clone, Default)]
struct Map<R: Rng>([[u8; 4]; 4], usize, R);

impl<R: Rng> Map<R> {
    fn write(&self, out: &mut Stdout) -> std::io::Result<()> {
        const WIDTH: u16 = 24;
        const HEIGHT: u16 = 10;
        let (columns, rows) = terminal::size()?;
        let x = columns.saturating_sub(WIDTH) / 2;
        let mut y = rows.saturating_sub(HEIGHT) / 2;
        let blank = " ".repeat(WIDTH as usize);
        queue!(
            out,
            ResetColor,
            SetBackgroundColor(Color::Black),
            SetForegroundColor(Color::Grey),
            MoveTo(x, y),
            Print(&blank),
            MoveTo(x, y + 1),
            Print(format_args!("  SCORE {:14}  ", self.1)),
            MoveTo(x, y + 2),
            Print(&blank),
            MoveTo(x, y + 3),
            Print(" ╭────────────────────╮ ")
        )?;
        y += 4;
        for i in self.0 {
            queue!(out, MoveTo(x, y), Print(" │"))?;
            for exponent in i {
                let label = if exponent == 0 {
                    "  .  ".to_owned()
                } else {
                    format!("{:^5}", 1 << exponent)
                };
                queue!(out, SetForegroundColor(tile_color(exponent)), Print(label))?;
            }
            queue!(out, SetForegroundColor(Color::Grey), Print("│ "))?;
            y += 1;
        }
        queue!(
            out,
            MoveTo(x, y),
            Print(" ╰────────────────────╯ "),
            MoveTo(x, y + 1),
            Print(&blank),
            ResetColor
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

fn tile_color(exponent: u8) -> Color {
    const COLORS: [Color; 6] = [
        Color::Blue,
        Color::Cyan,
        Color::Green,
        Color::Yellow,
        Color::Red,
        Color::Magenta,
    ];
    let Some(index) = exponent.checked_sub(1) else {
        return Color::Grey;
    };
    COLORS[usize::from(index) % COLORS.len()]
}

#[derive(Default)]
struct State<R: Rng> {
    map: Map<R>,
    history: Vec<Map<R>>,
}

fn refresh(state: &State<impl Rng>, out: &mut Stdout) -> std::io::Result<()> {
    state.map.write(out)?;
    out.flush()
}

fn step(state: &mut State<impl Rng + Clone>, out: &mut Stdout) -> std::io::Result<bool> {
    state.map.new_num();
    refresh(state, out)?;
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
            Event::Resize(_, _) => {
                queue!(out, Clear(ClearType::All))?;
                refresh(state, out)?;
            }
            _ => continue,
        }
    }
    state.history.push(state.map.clone());
    Ok(true)
}

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, terminal::Clear(terminal::ClearType::All), Hide)?;
    let mut state: State<SmallRng> = State {
        map: Map([[0; 4]; 4], 0, rand::make_rng()),
        history: Vec::new(),
    };
    state.history.push(state.map.clone());
    while step(&mut state, &mut out)? {}
    execute!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    Ok(())
}
