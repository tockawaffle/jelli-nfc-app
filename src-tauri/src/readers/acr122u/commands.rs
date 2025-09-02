use pcsc::Context;
use pcsc::{Protocols, ReaderState, ShareMode, State as PcscState};
use serde::Serialize;
use std::ffi::CString;
use std::time::Duration;
use tauri::{ipc::InvokeError, State};

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

use crate::readers::acr122u::reader::util::wait_for_card_and_connect;
use crate::readers::acr122u::utils::apdu::transmit_check_status;
use crate::readers::acr122u::{
    card::read::read_block, card::write::write_block, reader::connect::reader,
    utils::errors::ReaderError,
};

/// This will be used by the backend to keep the connection alive and pass the Context to other functions.
pub(crate) struct FullReaderResult {
    pub(crate) ctx: Context,
    pub(crate) reader: String,
}

/// This will be used by the frontend to keep track of the cancel flag.
#[derive(Default)]
pub(crate) struct ReadState {
    pub(crate) cancel_flag: Arc<AtomicBool>,
    pub(crate) read_in_progress: Arc<Mutex<bool>>,
}

#[derive(Default)]
pub(crate) struct WriteState {
    pub(crate) cancel_flag: Arc<AtomicBool>,
}

/// FrontEnd expects a JSON object with a single field "reader" containing the reader name.
#[derive(Serialize)]
pub(crate) struct ReaderResult {
    pub(crate) reader: String,
}

/** Functions for Commands */

/// Connects to the reader, sets the Context and Reader name to the Backend struct and Reader name to the FrontEnd struct.
///
/// This function does not take any arguments, but it needs to be called first to set the Context and Reader name.
/// If not called first, everything else will fail miserably.
///
/// # Returns
///
/// * `Ok(FullReaderResult)` - If the connection is successful.
/// * `Err(ReaderError)` - If an error occurs during the connection.
pub(crate) fn connect() -> Result<FullReaderResult, ReaderError> {
    match reader() {
        Ok((ctx, reader)) => Ok(FullReaderResult { ctx, reader }),
        Err(e) => Err(e),
    }
}

/// Validates the given PC/SC context.
///
/// # Arguments
///
/// * `context` - A reference to the PC/SC context.
///
/// # Returns
///
/// * `true` if the context is valid.
/// * `false` if the context is invalid.
// Context validation is implicit through subsequent operations; no explicit check is needed.

/// Reads data from a specified block on the card.
///
/// # Arguments
///
/// * `block_number` - The block number to read from.
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(Vec<u8>)` - The data read from the block.
/// * `Err(ReaderError)` - If an error occurs during the read operation.
async fn mcp_read(block_number: u16, state: Arc<ReadState>) -> Result<Vec<u8>, ReaderError> {
    // Use the FullReaderResult struct to get the Context and Reader name
    let connect = match connect() {
        Ok(result) => result,
        Err(e) => {
            return Err(e);
        }
    };

    let context = connect.ctx.clone();
    let reader_name = connect.reader;
    let read = read_block(
        context,
        reader_name,
        block_number,
        &state.cancel_flag,
        None,
        None,
        None,
    )
    .await?;
    Ok(read)
}

/** Actual Commands */

/// Connects to the reader and returns the reader name.
///
/// # Returns
///
/// * `Ok(ReaderResult)` - If the connection is successful.
/// * `Err(InvokeError)` - If an error occurs during the connection.
#[tauri::command]
pub(crate) fn connect_reader() -> Result<ReaderResult, InvokeError> {
    let result = connect().map_err(|e| InvokeError::from(e))?;
    Ok(ReaderResult {
        reader: result.reader,
    })
}

/// Reads data from a specified block on the card.
///
/// # Arguments
///
/// * `block_number` - The block number to read from.
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(String)` - The data read from the block as a UTF-8 string.
/// * `Err(InvokeError)` - If an error occurs during the read operation.
#[tauri::command]
pub(crate) async fn read_card(
    block_number: u16,
    state: State<'_, Arc<ReadState>>,
) -> Result<String, InvokeError> {
    let cancel_flag = state.cancel_flag.clone();
    cancel_flag.store(false, Ordering::SeqCst);

    let read_in_progress = Arc::clone(&state.read_in_progress);

    // Ensure that only one read operation can be in progress at a time
    {
        let mut in_progress = read_in_progress.lock().unwrap();
        if *in_progress {
            println!("Read already in progress.");
            return Err(InvokeError::from(ReaderError::CardError(
                "Read already in progress.".to_string(),
                pcsc::Error::ServerTooBusy,
            )));
        }
        *in_progress = true;
    } // MutexGuard is dropped here to release the lock

    let state_clone = state.inner().clone();

    let result = mcp_read(block_number, state_clone).await;
    let mut in_progress = read_in_progress.lock().unwrap(); // Re-acquire the lock to ensure we're modifying the most up-to-date state
    *in_progress = false; // Ensure this line executes regardless of success or failure

    match result {
        Ok(data) => {
            let data = String::from_utf8(data);
            match data {
                Ok(data) => Ok(data),
                Err(e) => Err(InvokeError::from(ReaderError::CardError(
                    e.to_string(),
                    pcsc::Error::UnknownError,
                ))),
            }
        }
        Err(e) => Err(InvokeError::from(e)),
    }
}

/// Cancels the read operation.
///
/// # Arguments
///
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(())` - If the cancel operation is successful.
#[tauri::command]
pub(crate) fn cancel_read(state: State<'_, Arc<ReadState>>) -> Result<(), InvokeError> {
    state.cancel_flag.store(true, Ordering::SeqCst);
    Ok(())
}

/// Cancels the write operation.
///
/// # Arguments
///
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(())` - If the cancel operation is successful.
#[tauri::command]
pub(crate) fn cancel_write(state: State<'_, Arc<WriteState>>) -> Result<(), InvokeError> {
    state.cancel_flag.store(true, Ordering::SeqCst);
    Ok(())
}

/// Writes data to a specified block on the card.
///
/// # Arguments
///
/// * `block_number` - The block number to write to.
/// * `data` - The data to write.
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(())` - If the write operation is successful.
/// * `Err(ReaderError)` - If an error occurs during the write operation.
async fn mcp_write(
    block_number: u16,
    data: String,
    state: Arc<WriteState>,
) -> Result<(), ReaderError> {
    // Use the FullReaderResult struct to get the Context and Reader name
    let connect = match connect() {
        Ok(result) => result,
        Err(e) => {
            return Err(e);
        }
    };

    let context = connect.ctx.clone();
    let reader_name = connect.reader;

    let mut buffer = vec![0; 16];
    let data_len = data.len();
    let copy_len = std::cmp::min(data_len, buffer.len());
    buffer[..copy_len].copy_from_slice(&data.as_bytes()[..copy_len]);

    let result = write_block(
        context,
        reader_name,
        block_number,
        buffer,
        Option::from(16),
        &state.cancel_flag,
    )
    .await?;

    if result {
        Ok(())
    } else {
        Err(ReaderError::CardError(
            "Write failed.".to_string(),
            pcsc::Error::CardNotAuthenticated,
        ))
    }
}

/// Converts a byte slice to an uppercase hex string without separators.
fn to_hex_upper(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<String>()
}

/// Gets the UID (NFC ID) of the currently presented card.
///
/// Returns the UID as an uppercase hex string (no separators).
#[tauri::command]
pub(crate) fn get_card_uid(state: State<'_, Arc<ReadState>>) -> Result<String, InvokeError> {
    let connect = connect().map_err(|e| InvokeError::from(e))?;
    let context = connect.ctx.clone();
    let reader_name = connect.reader;

    // Wait for a card and start a transaction
    let mut card = wait_for_card_and_connect(&context, &reader_name, &state.cancel_flag)
        .map_err(|e| InvokeError::from(e))?;
    let tx = card
        .transaction()
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;

    // FF CA 00 00 00  → Get UID
    let cmd = [0xFFu8, 0xCA, 0x00, 0x00, 0x00];
    let mut buf = [0u8; 32];
    let body =
        transmit_check_status(&tx, "get_uid", &cmd, &mut buf).map_err(|e| InvokeError::from(e))?;
    Ok(to_hex_upper(body))
}

/// Gets the ATR (pseudo-ATR) of the currently presented card.
///
/// Returns the ATR as an uppercase hex string (no separators).
#[tauri::command]
pub(crate) fn get_card_atr(state: State<'_, Arc<ReadState>>) -> Result<String, InvokeError> {
    let connect = connect().map_err(|e| InvokeError::from(e))?;
    let context = connect.ctx.clone();
    let reader_name = connect.reader;

    let mut card = wait_for_card_and_connect(&context, &reader_name, &state.cancel_flag)
        .map_err(|e| InvokeError::from(e))?;
    let tx = card
        .transaction()
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;
    let status = tx
        .status2_owned()
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;
    let atr = status.atr();
    Ok(to_hex_upper(atr))
}

/// Gets the connected reader firmware version string (e.g., "ACR122U123").
///
/// Returns a string with the reader firmware version.
#[tauri::command]
pub(crate) fn get_reader_firmware() -> Result<String, InvokeError> {
    let connect = connect().map_err(|e| InvokeError::from(e))?;
    let context = connect.ctx.clone();
    let reader_name = connect.reader;

    // Direct connection to reader (no card needed) to issue reader command
    let reader_cstr = CString::new(reader_name).map_err(|_| {
        InvokeError::from(ReaderError::UnsupportedReader("Invalid reader name".into()))
    })?;
    let mut card = context
        .connect(&reader_cstr, ShareMode::Direct, Protocols::ANY)
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;
    let tx = card
        .transaction()
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;

    // FF 00 48 00 00 → Get Firmware Version
    let cmd = [0xFFu8, 0x00, 0x48, 0x00, 0x00];
    let mut buf = [0u8; 64];
    let body = transmit_check_status(&tx, "get_firmware_version", &cmd, &mut buf)
        .map_err(|e| InvokeError::from(e))?;
    let version = String::from_utf8_lossy(body).trim_matches('\0').to_string();
    Ok(version)
}

/// Checks if a card is currently present on the reader.
///
/// Returns true if a card is present; false otherwise.
#[tauri::command]
pub(crate) fn is_card_present() -> Result<bool, InvokeError> {
    let connect = connect().map_err(|e| InvokeError::from(e))?;
    let context = connect.ctx.clone();
    let reader_name = connect.reader;

    let reader_cstr = CString::new(reader_name).map_err(|_| {
        InvokeError::from(ReaderError::UnsupportedReader("Invalid reader name".into()))
    })?;
    let mut states = [ReaderState::new(reader_cstr, PcscState::UNAWARE)];
    context
        .get_status_change(Some(Duration::from_millis(0)), &mut states)
        .map_err(|e| InvokeError::from(ReaderError::PcscError(e)))?;
    Ok(states[0].event_state().contains(PcscState::PRESENT))
}

/// Writes data to a specified block on the card.
///
/// # Arguments
///
/// * `block_number` - The block number to write to.
/// * `data` - The data to write.
/// * `state` - The state containing the cancel flag.
///
/// # Returns
///
/// * `Ok(())` - If the write operation is successful.
/// * `Err(InvokeError)` - If an error occurs during the write operation.
#[tauri::command]
pub(crate) async fn write_card(
    block_number: u16,
    data: String,
    state: State<'_, Arc<WriteState>>,
) -> Result<bool, InvokeError> {
    let cancel_flag = state.cancel_flag.clone();
    cancel_flag.store(false, Ordering::Relaxed);

    let state_clone = state.inner().clone();

    let result = mcp_write(block_number, data, state_clone).await;
    match result {
        Ok(_) => Ok(true),
        Err(e) => Err(InvokeError::from(e)),
    }
}

/// Gets the connection to the reader and returns the reader name.
///
/// # Returns
///
/// * `Ok(String)` - The reader name if the connection is successful.
/// * `Err(ReaderError)` - If an error occurs during the connection.
#[tauri::command]
pub(crate) fn get_connection() -> Result<String, ReaderError> {
    match connect() {
        Ok(result) => Ok(result.reader),
        Err(e) => Err(e),
    }
}
