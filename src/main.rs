use std::{io, io::Write as _, num, time};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout());
    eprintln!("Print stats every 10 seconds....");

    let mut g = uuid7::V7Generator::with_rand010(rand::rng());
    g.set_rollback_allowance(1);
    let mut counters = Counters::default();
    let mut ts_prev_print = get_timestamp();
    loop {
        let ts = get_timestamp();
        counters.count += 1;
        let id = g.generate_or_abort_with_ts(ts).unwrap_or_else(|| {
            counters.clock_rollback += 1;
            g.generate_or_reset_with_ts(ts)
        });

        out.write_all(id.encode().as_bytes()).unwrap();
        out.write_all(b"\n").unwrap();

        if ts >= ts_prev_print + 10_000 {
            counters.print_stats();
            counters = Counters::default();
            ts_prev_print = ts;
        }
    }
}

#[inline(always)]
fn get_timestamp() -> u64 {
    time::SystemTime::now()
        .duration_since(time::UNIX_EPOCH)
        .expect("clock may have gone backwards")
        .as_millis() as u64
}

#[derive(Debug, Default)]
struct Counters {
    count: num::Saturating<usize>,
    clock_rollback: num::Saturating<usize>,
}

impl Counters {
    fn print_stats(&self) {
        eprintln!(
            "Total {}, ClockRollback {}",
            self.count, self.clock_rollback
        );
    }
}
