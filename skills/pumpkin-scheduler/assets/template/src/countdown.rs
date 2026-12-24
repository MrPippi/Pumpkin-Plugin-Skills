use std::sync::{Mutex, MutexGuard, PoisonError};

use pumpkin_plugin_api::{
    Server, TextComponent,
    command::{Arg, CommandError, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
    scheduler,
};

pub const SECONDS: &str = "seconds";
pub const MIN_SECONDS: i32 = 1;
pub const MAX_SECONDS: i32 = 600;
/// The server aims at 20 ticks a second; a slow server takes longer than a second for them.
const TICKS_PER_SECOND: u64 = 20;

struct Countdown {
    task: u32,
    left: u32,
}

/// The one countdown that may run. Never held across an `.await`.
static RUNNING: Mutex<Option<Countdown>> = Mutex::new(None);

fn running() -> MutexGuard<'static, Option<Countdown>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

fn announce(server: &Server, message: &str) {
    tracing::info!("countdown: {message}");
    for player in server.get_all_players() {
        player.send_system_message(TextComponent::text(message), false);
    }
}

/// What one run of the task has to say, decided while the lock is held.
enum Step {
    Number(u32),
    Finished(u32),
    Stopped,
}

fn next_step() -> Step {
    let mut running = running();
    match running.as_mut() {
        // Cancelled after this run was already started.
        None => Step::Stopped,
        Some(countdown) if countdown.left == 0 => {
            let task = countdown.task;
            *running = None;
            Step::Finished(task)
        }
        Some(countdown) => {
            let left = countdown.left;
            countdown.left -= 1;
            Step::Number(left)
        }
    }
}

async fn run(server: Server) {
    // Shared state is read and changed in one step, under the lock, before anything else: two
    // runs of a repeating task can overlap when one of them is suspended at an `.await`.
    match next_step() {
        Step::Number(left) => announce(&server, &left.to_string()),
        Step::Finished(task) => {
            // A repeating task runs until it is cancelled, also from inside itself.
            scheduler::cancel_task(task);
            announce(&server, "Go!");
        }
        Step::Stopped => {}
    }
}

pub struct Start;

impl CommandHandler for Start {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let Arg::Num(Ok(Number::Int32(seconds))) = args.get_value(SECONDS) else {
            return Err(failed("The number of seconds is missing."));
        };
        let left = u32::try_from(seconds).map_err(|_| failed("The number of seconds is negative."))?;
        {
            let mut running = running();
            if running.is_some() {
                return Err(failed("A countdown is already running."));
            }
            // Scheduling and storing the id are one step without an `.await` in between, so the
            // first run cannot happen before the id is stored.
            let task = scheduler::schedule_repeating_task(0, TICKS_PER_SECOND, |server| async move { run(server).await });
            *running = Some(Countdown { task, left });
        }
        sender.send_message(TextComponent::text(&format!("Counting down from {seconds}.")));
        Ok(seconds)
    }
}

pub struct Stop;

impl CommandHandler for Stop {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        // Take the record first: a run that is already on its way then finds nothing to do.
        let Some(countdown) = running().take() else {
            return Err(failed("No countdown is running."));
        };
        scheduler::cancel_task(countdown.task);
        sender.send_message(TextComponent::text("Countdown stopped."));
        Ok(1)
    }
}
