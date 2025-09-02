use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use pcsc::{Card, Context, Protocols, ReaderState, ShareMode, State};

use crate::readers::acr122u::utils::errors::{ReaderError, Result};

pub(crate) fn wait_for_card_and_connect(
    ctx: &Context,
    reader_name: &str,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<Card> {
    let reader_cstr = CString::new(reader_name)
        .map_err(|_| ReaderError::UnsupportedReader("Invalid reader name".into()))?;
    let mut reader_states = [ReaderState::new(reader_cstr, State::UNAWARE)];
    loop {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ReaderError::OperationCancelled("Wait for card".into()));
        }
        ctx.get_status_change(None, &mut reader_states)
            .map_err(ReaderError::PcscError)?;
        if reader_states[0].event_state().contains(State::PRESENT) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let card = ctx
        .connect(reader_states[0].name(), ShareMode::Shared, Protocols::ANY)
        .map_err(ReaderError::PcscError)?;
    Ok(card)
}
