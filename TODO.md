# ripe — TODO

Rules: one task per commit, and commit the current state before starting a refactor
task. The architecture tasks are ordered — each one makes the next cheaper.

## Architecture refactor

Verify: `cargo test`; demo reads and writes; a failed write must roll back.


### A8. Small cleanups (old tasks 1, 8, 9, 10 — checked, but not done in code)

- `Config`: make `load` an associated function returning `Config`, `derive(Default)`,
  delete `Config::new` and `Config::save` (both still exist and `save` warns).
- `Context.config` is never read — drop the field, keep the loaded path.
- seed.rs upsert: use `excluded.amount` and drop the `?6` parameter. Also use
  `PRODUCTS.choose(&mut rng)` instead of `gen_range`.
- Wire or drop the ignored flags: `list -w` is parsed but `run_list` ignores it;
  `search -j` is parsed but `run_search` ignores it.
- Delete unused code: `impl Display for Command`, `RecError::ParseBool` (both
  verified unused).
- `parse_date` takes `&str` instead of `String`.

### A11. Parse into typed intent

`Command::Add` holds `expiry: String`, `unit: String`, and an unchecked `quantity: i64`.
`run_add` then re-parses all three: `parse_date`, `Capacity::construct` (which calls
`Unit::parse`), and a hand-written `quantity < 0` check. Validation of the *word* sits
in the action. That is why the actions layer still needs `InputError`, and why
`InputError::AddAmountBelowZero` exists only to be printed at `actions.rs:91`.

- `Command::Add { name: String, expiry: NaiveDate, capacity: Capacity, category:
  String }`. In `parse_add`, read the quantity and unit args together and call
  `Capacity::construct`, because `Unit::parse` rescales (`kg` → grams). The parsed
  `Capacity` is already correct, so `run_add` builds no `Capacity`.
- Reject `quantity <= 0` in `parse_add` with one new `InputError::BadAmount`. Do the
  same for the amount in `parse_consume` and for a negative `within` in `shop`,
  `expiry`, and `list`.
- `Item { name, expiry: NaiveDate, category, capacity }`. Replace `Item::from_parts`
  with a constructor that takes the parsed `Capacity`. `add_item` writes
  `item.expiry.format("%Y-%m-%d")`, so the stored text does not change.
- `StoredItem.expiry` stays `String`. The read side only prints and sorts text, and
  expiry stays `YYYY-MM-DD` text in the database (see Decisions).
- Delete `InputError::AddAmountBelowZero` and `InputError::ParseBool`. `Unit::parse`
  stays infallible (its `Piece(String)` fallback), so this adds no unit error.
- Keep every `date_parsing.rs` test. Adapt them to the `NaiveDate` return.

Verify: `cargo test` green, including the 22 parser `matches!` assertions; `add milk
2026-01-31 1 l dairy` stores the same row as before; `add milk 2026-01-31 -2 l dairy`
fails at the parse step; `grep -n 'InputError' src/actions.rs` is empty.

### A12. Report: a command returns a value, not stdout

`actions.rs` prints in 12 places (lines 73, 91, 98, 131, 154, 159, 172, 184, 203, 216,
228, 237) while `main.rs` also prints. Two owners for one job. A message printed inside
`run_add` cannot get a line number (task 19) and cannot render as JSON (`search -j`,
which A8 says is parsed and then ignored). `InputError::NotEnoughItems` at line 159 is
built only to be printed and thrown away — a valid command that reality refused is not
a fault.

- Add `Report`, in `actions.rs` at first. Move it to `report.rs` only if it grows:

```rust
pub(crate) enum Report {
  Items(Vec<StoredItem>),
  Events(Vec<Event>),
  Message(String),  // "Seeded 20 products."
  Refused(String),  // "You have 2 eggs, but you want 5."
  Quit,
  None,
}
```

- Every `run_*` returns `Result<Report, StorageError>`. No `println!` may survive in
  `actions.rs`.
- `output.rs` gains `pub(crate) fn render(report: Report)` — the only place that
  prints a command result. Move all 12 strings there. `print_stored_items` and
  `print_event_rows` become the `Items` and `Events` arms.
- `Report::Refused` carries the domain refusals: not enough items, an unknown id for
  `consume`, an unknown command name for `help`. They are `Ok`, never `Err`.
- Make `command_about` return `Option<&CommandInfo>`, so `run_help` can return
  `Ok(Report::Refused(..))` and `print_help` stops returning a `Result`. This closes
  the A7 single-table seam.
- `Report::Quit` replaces `Outcome`. Delete `Outcome` from `command.rs` — it is
  runtime control flow, not parsed text. Then delete `RunError` from A10.
- `main` renders `Ok(report)`, prints `Err(e)`, and continues. `Message` and `Refused`
  print the same way today; only task 19 separates them.
- Add one in-memory test (`Connection::open_in_memory()`, per Decisions) that asserts
  `Report::Refused` for a `consume` of more than storage holds. It is the first test
  that checks an action without scraping stdout.

Verify: `cargo test`; run the full demo on a copy of the database and diff the output
against today's — it must be identical; `grep -c 'println!' src/actions.rs` prints 0;
`consume` with too much keeps the prompt alive.

### A13. The caller owns the transaction

`Command::run` opens the transaction at `actions.rs:15` and commits at line 44. So one
failing `tx.commit()` travels to `main` and ends the REPL with exit 1. A locked database
or a full disk should print, roll back, and keep the prompt. Task 19 needs one
transaction over N commands, which is impossible while `run` owns it, and task 17
(`clean`) needs the same shape.

- Move `Command::run` out of `impl Command` into
  `actions::run(tx: &Transaction, command: Command) -> Result<Report, StorageError>`.
  The dispatch stays one `match` (Decisions: P3 unchanged).
- `main` per line: `let tx = conn.transaction()?;` → `actions::run(&tx, cmd)` → on
  `Ok` call `tx.commit()?`, on `Err` drop `tx` (rusqlite rolls back on drop) and
  print. `Quit` commits and then breaks.
- Reads keep running inside that transaction. Do not add a second path for them.
- Make `storage.rs` uniform: `add_item` (line 192) and `read_items` (line 71) take
  `&Transaction`. Today they take `&Connection` and work only because `Transaction`
  derefs to it. Keep `&Connection` for the open and schema helpers that `setup.rs`
  calls before any transaction exists.
- Fold in the A8 `insert_log` item: pass one `LogRow { action, item, amount, unit,
  expiry }` instead of 6 positional args (line 250).
- Decide, then record in Decisions: `delete_database` removes the database file, and
  that now happens while a transaction is open. Either run it after the transaction is
  dropped, or move that one command into `main`.

Verify: `cargo test`; demo writes and reads back; force a failing write (`consume` an
amount that trips `CHECK (amount >= 0)`) and confirm the row is unchanged, the error
prints once, and the prompt stays; hold a lock from another process (`sqlite3` with
`BEGIN IMMEDIATE;`) and confirm the REPL survives it.

## Features

### 15. `stats` on the event log

`GROUP BY` queries on `event`, served by A2-style functions in storage.rs.

- Waste last month: `SELECT unit, SUM(amount) FROM event WHERE action IN
  ('expire','delete') AND date(ts) >= date('now', '-30 days') GROUP BY unit`.
  (`expire` events only exist after task 17.)
- Most consumed: `SELECT item, SUM(amount) FROM event WHERE action = 'consume'
  GROUP BY item ORDER BY 2 DESC LIMIT 1`.
- Average lifetime: pair `add` with `expire`/`delete` per (item, expiry) — the
  expiry column is already in the events.
- Caveat: `date(ts)` must parse the stored timestamp text. If SQLite rejects the
  chrono format, make `insert_log` store `Local::now().format("%Y-%m-%d %H:%M:%S")`
  instead of `to_string()` — still chrono-for-the-timestamp only.
- New `stats` command: parser arm in command.rs, `run_stats` in actions.rs,
  output in output.rs.

### 16. `repeat`

`repeat milk 2026-01-15` copies the last `add` event for the item with a new expiry.

- Gotcha: events store no category. Either look it up from the item table by name,
  or add a category column to `event` — that needs an A3 migration first.
- Reuse `add_item`'s upsert so repeated adds merge like normal adds.

### 17. `clean`

One transaction: log every expired row as an `expire` event, then
`DELETE FROM item WHERE date(expiry) < date('now')`. Print how many rows went.

### 18. Config paths

Move config and data out of `./src`: `~/.config/ripe/config.json` and
`~/.local/share/ripe/ripe.db` (XDG). Create parent directories on open. Keep the
JSON format. Decide: read `$HOME` by hand or add the `dirs` crate.

### 19. File-based batch

Read commands from a file, run all in ONE transaction, all-or-nothing.

- Writes only: `add`, `consume`, `clean`. Refuse reads inside a batch.
- Fail on first error, report the line number, roll back everything.
  Needs A5 (errors as values) and A6 (one transaction for writes).
- Dry-run flag: parse every line first, print the results, run only when all parse.
- Do NOT build a queue mode in the REPL (`batch begin` / `batch run`). Modes add
  state. The file approach gives atomicity without a mode.

## Decisions (do not revisit without a reason)

- `Command` stays an enum with one `match`. The command set is closed, and `match`
  keeps exhaustiveness checking. No trait-per-command.
- The event log is a self-contained snapshot (name, amount, unit, expiry copied in).
  No foreign key; deleting an item never touches the log.
- Event timestamps: chrono only stamps them. Stored and printed values are plain
  text, cut to 16 chars for display.
- No `ItemStore` trait (old optional task 14): `Connection::open_in_memory()`
  integration tests are enough for this size.
- Errors are named by owner (`InputError`, `StorageError`, `SetupError`), never by
  fate. No wrapper enum and no `is_fatal()`: parse errors and storage errors never
  meet, because parsing and running are two steps in the loop (A10).
- Only `output.rs` prints a command result. `actions.rs` returns a `Report` value. A
  printed message cannot be prefixed with a line number or re-rendered (A12).
- A domain refusal ("not enough items") is `Ok(Report::Refused)`, not an error. The
  caller decides whether a refusal aborts a batch (A12, task 19).
- Layout (P3, done): `command.rs` = parsing, `actions.rs` = dispatch,
  `output.rs` = printing, `storage.rs` = data. Keep the seams.

## Out of scope (do not build)

- No user accounts, sync, barcode scanning, or product databases.
- No web UI or mobile app.
- No notifications, spoilage prediction, price tracking, or recipes.

Keep it a single-user terminal app. A good terminal inventory beats a bad web one.
