//! The threads calls run on, and the stack each is given (detailed design 13, section 3, "Threads for it").
//!
//! Every call runs on a thread of the runtime's blocking pool, and one program serves every design of a folder, so a
//! call that ran out of stack would end the program for all of them. The language gives a thread 2 MiB when nobody
//! says; reflow2 was ended at that size by a line of reasoning about 2,000 steps deep, and set 16 MiB, about three
//! times the most it measured (its `runtime.rs`, 2026-10-26). A stack is address space: memory is used only for the
//! pages a call touches.

use tokio::runtime::{Builder, Runtime};

/// The stack of each of the runtime's threads: 16 MiB, reflow2 0.105.0's.
pub const STACK: usize = 16 << 20;

/// The runtime the program answers on, with room for `blocking` threads that may block, or the runtime's own number.
pub fn runtime(blocking: Option<usize>) -> std::io::Result<Runtime> {
    let mut builder = Builder::new_multi_thread();
    builder.enable_all().thread_stack_size(STACK);
    if let Some(threads) = blocking {
        builder.max_blocking_threads(threads);
    }
    builder.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes `levels` deep, each level holding 64 KiB of stack that is written and read back.
    #[inline(never)]
    fn deep(levels: usize) -> usize {
        let mut held = [0u8; 64 * 1024];
        std::hint::black_box(&mut held)[levels % 1024] = 1;
        let below = if levels == 0 { 0 } else { deep(levels - 1) };
        below + usize::from(std::hint::black_box(&held)[levels % 1024])
    }

    #[test]
    fn a_call_may_use_far_more_stack_than_a_thread_is_given_unasked() {
        for blocking in [None, Some(8)] {
            let runtime = runtime(blocking).expect("a runtime");
            // 160 levels hold 10 MiB: five times the 2 MiB a thread gets when nobody says.
            let there = runtime
                .block_on(async { tokio::task::spawn_blocking(|| deep(159)).await })
                .expect("the call ended the thread");
            assert_eq!(there, 160);
        }
    }
}
