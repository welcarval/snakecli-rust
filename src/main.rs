use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders},
};
use std::time::{Duration, Instant};

const LARGURA_CELULA: u16 = 2;
const COLS: u16 = 11;
const ROWS: u16 = 12;

struct Position {
    x: u16,
    y: u16,
}

struct GameBlock {
    position: Position,
}
struct SnakeBody{game_block: GameBlock}
impl SnakeBody {
    fn go_up(&mut self) {
        self.game_block.position.y -= 1
    }

    fn go_down(&mut self) {
        self.game_block.position.y += 1
    }

    fn go_left(&mut self) {
        self.game_block.position.x -= 1
    }

    fn go_right(&mut self) {
        self.game_block.position.x += 1
    }
}
enum Direction {
    UP,
    DOWN,
    LEFT,
    RIGHT,
}

struct Snake {
    direction: Direction,
    body: Vec<SnakeBody>,
}

impl Snake {
    fn move_one_block(&mut self) {
        match self.direction {
            Direction::UP => {
                for block in &mut self.body {
                    block.go_up()
                }
            },
            Direction::DOWN => {
                for block in &mut self.body {
                    block.go_down()
                }
            }
            Direction::LEFT => {
                for block in &mut self.body {
                    block.go_left()
                }
            }
            Direction::RIGHT => {
                for block in &mut self.body {
                    block.go_right()
                }
            }
        }
    }
}

struct Timer {
    intervalo: Duration,
    acumulado: Duration,
}

impl Timer {
    fn new(intervalo: Duration) -> Self {
        Self {
            intervalo,
            acumulado: Duration::ZERO,
        }
    }

    fn atualizar(&mut self, dt: Duration) -> bool {
        self.acumulado += dt;
        if self.acumulado >= self.intervalo {
            self.acumulado -= self.intervalo;
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut terminal = ratatui::init();
    let mut jogador_x: u16 = 0;
    let mut jogador_y: u16 = 0;
    let mut ultimo_quadro = Instant::now();
    let mut timer_queda = Timer::new(Duration::from_millis(500));

    loop {

        let agora = Instant::now();
        let dt = agora.duration_since(ultimo_quadro);
        ultimo_quadro = agora;

        let espera_maxima = timer_queda.intervalo.saturating_sub(timer_queda.acumulado);

        if event::poll(espera_maxima).expect("erro no poll") {
            if let Event::Key(tecla) = event::read().expect("erro ao ler tecla") {
                match tecla.code {
                    KeyCode::Up => jogador_y = jogador_y.saturating_sub(1),
                    KeyCode::Down => jogador_y = (jogador_y + 1).min(ROWS - 1),
                    KeyCode::Left => jogador_x = jogador_x.saturating_sub(1),
                    KeyCode::Right => jogador_x = (jogador_x + 1).min(COLS - 1),
                    KeyCode::Char('q') => break,
                    _ => {}
                }
            }
        }

        let agora_pos_poll = Instant::now();
        let dt_real = agora_pos_poll.duration_since(ultimo_quadro);
        ultimo_quadro = agora_pos_poll;

        if timer_queda.atualizar(dt_real) {
            jogador_y += 1;
        }

        terminal
            .draw(|frame| {
                let rect = Rect::new((frame.area().width / 2) - 12, 0, 24, 12);
                let area = frame.area();
                frame.render_widget(
                    Block::default().title(" Grade 10x10 ").borders(Borders::ALL),
                    rect,
                );

                let buf = frame.buffer_mut();

                // 2. Pinta a célula inteira do jogador por cima
                pintar_celula_grade(buf, area, rect.x / 2 + jogador_x, rect.y + jogador_y, Color::Yellow);
            })
            .expect("erro ao desenhar");
    }

    ratatui::restore();
}

fn pintar_celula_grade(buf: &mut Buffer, area: Rect, gx: u16, gy: u16, cor_fundo: Color) {
    let x_base = area.x + 1 + gx * LARGURA_CELULA;
    let y_base = area.y + 1 + gy;
    let estilo = Style::default().bg(cor_fundo);

    for dx in 0..LARGURA_CELULA {
        let x = x_base + dx;
        if x < area.x + area.width.saturating_sub(1)
            && y_base < area.y + area.height.saturating_sub(1)
        {
            if let Some(celula) = buf.cell_mut((x, y_base)) {
                celula.set_char(' ').set_style(estilo);
            }
        }
    }
}
