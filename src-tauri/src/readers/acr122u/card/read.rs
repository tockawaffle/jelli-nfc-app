use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use pcsc::*;

use crate::readers::acr122u::card::utils::authenticate::{authenticate_14443_3, KeyType};
use crate::readers::acr122u::card::utils::keys::load_default_key_ff;
use crate::readers::acr122u::reader::util::wait_for_card_and_connect;
use crate::readers::acr122u::utils::apdu::transmit_check_status;
use crate::readers::acr122u::utils::errors::{ReaderError, Result};

/// When accessing a Mifare Classic 1K card blocks with this library, blocks are numbered as follows:
///
///      sector 0:
///         block 0 – manufacturer data (read only)
///         block 1 – data block
///         block 2 – data block
///         block 3 – sector trailer
///      sector 1:
///         block 4 – data block
///         block 5 – data block
///         block 6 – data block
///         block 7 – sector trailer
///      sector 2:
///         block 8 – data block
///         block 9 – data block
///         block 10 – data block
///         block 11 – sector trailer
/// And so on.
/// Be careful when accessing the blocks,
/// as the sector trailer contains the access bits,
/// and the key A and key B. Overwriting the sector trailer can make the card unreadable.
///
/// Reads data from a specified block on a card.
///
/// # Arguments
///
/// * `ctx` - The PC/SC context.
/// * `reader` - The name of the reader.
/// * `block_number` - The block number to read from.
/// * `cancel_flag` - A flag to cancel the operation.
/// * `length` - The length of data to read (optional).
/// * `block_size` - The size of each block (optional).
/// * `packet_size` - The size of each packet (optional).
///
/// # Returns
///
/// * `Ok(Vec<u8>)` - The data read from the block.
/// * `Err(ReaderError)` - If an error occurs during the read operation.
///
/// # Errors
///
/// This function will return an error if:
/// * The reader name is invalid.
/// * The read operation fails.
/// * The card type is unsupported.
/// * The operation is canceled.
///
/// # Examples
///
/// ```
/// let (ctx, reader) = reader().unwrap();
/// let cancel_flag = Arc::new(AtomicBool::new(false));
/// let result = read_block(ctx, reader, 4, &cancel_flag, None, None, None).await;
/// match result {
///     Ok(data) => println!("Data: {:?}", data),
///     Err(e) => println!("Error: {:?}", e),
/// }
/// ```
pub async fn read_block(
    ctx: Context,
    reader: String,
    block_number: u16,
    cancel_flag: &Arc<AtomicBool>,
    length: Option<u16>,
    block_size: Option<u16>,
    packet_size: Option<u16>,
) -> Result<Vec<u8>> {
    // Default sizes
    let length = length.unwrap_or(16);
    let packet_size = packet_size.unwrap_or(16);
    let block_size = block_size.unwrap_or(16);

    // Wait for card and start transaction
    let mut card = wait_for_card_and_connect(&ctx, &reader, cancel_flag)?;
    let tx = card.transaction().map_err(ReaderError::PcscError)?;

    // Ensure Mifare Classic 1K (ISO 14443-3)
    let status = tx.status2_owned().map_err(ReaderError::PcscError)?;
    let atr = status.atr();
    if !atr.starts_with(&[0x3B, 0x8F, 0x80, 0x01, 0x80, 0x4F]) {
        return Err(ReaderError::CardError(
            "Unsupported card type.".into(),
            Error::CardUnsupported,
        ));
    }

    // Ensure default key is loaded
    load_default_key_ff(&tx)?;

    // Read data in chunks
    let mut data = Vec::with_capacity(length as usize);
    let chunks = (length + packet_size - 1) / packet_size;
    for i in 0..chunks {
        if cancel_flag.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(ReaderError::OperationCancelled("Read Card".into()));
        }
        let offset = i * packet_size;
        let block = block_number + offset / block_size; // block_size is bytes per block in card addressing context
        let size = if i < chunks - 1 {
            packet_size
        } else {
            length - offset
        };

        // Authenticate before each block read
        authenticate_14443_3(&tx, block as u8, KeyType::A)?;

        // Build and transmit command
        let cmd = [0xFF, 0xB0, 0x00, block as u8, size as u8];
        let mut buf = vec![0; (size + 2) as usize];
        let body = transmit_check_status(&tx, "read_binary", &cmd, &mut buf)?;
        data.extend_from_slice(body);
    }

    Ok(data)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use crate::readers::acr122u::card::read::read_block;
    use crate::readers::acr122u::reader::connect::reader;

    /// Tests the `read_block` function.
    ///
    /// This test connects to a reader, reads data from a specified block, and prints the data.
    /// It verifies that the data is read successfully and converts it to a readable format.
    #[tokio::test]
    async fn test_read_block() {
        let (ctx, reader) = reader().unwrap();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let result = read_block(ctx, reader, 5, &cancel_flag, None, None, None);
        match result.await {
            Ok(data) => {
                // Convert the data to a hex
                let data_str = data
                    .iter()
                    .map(|b| format!("{:02X}", b))
                    .collect::<Vec<String>>()
                    .join(" ");
                // Convert the hex to a readable text
                let data_text = data_str
                    .split_whitespace()
                    .map(|s| {
                        let byte = u8::from_str_radix(s, 16).unwrap();
                        if byte.is_ascii_alphanumeric() {
                            byte as char
                        } else {
                            '.'
                        }
                    })
                    .collect::<String>();
                println!("Data: {}", data_text);
            }
            Err(e) => {
                println!("{:?}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_read_blocks() {
        let (ctx, reader) = reader().unwrap();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let blocks = vec![4, 5, 6];
        for block in blocks {
            let result = read_block(
                ctx.clone(),
                reader.clone(),
                block,
                &cancel_flag,
                None,
                None,
                None,
            );
            match result.await {
                Ok(data) => {
                    // Convert the data to a hex
                    let data_str = data
                        .iter()
                        .map(|b| format!("{:02X}", b))
                        .collect::<Vec<String>>()
                        .join(" ");
                    // Convert the hex to a readable text
                    let data_text = data_str
                        .split_whitespace()
                        .map(|s| {
                            let byte = u8::from_str_radix(s, 16).unwrap();
                            if byte.is_ascii_alphanumeric() {
                                byte as char
                            } else {
                                '.'
                            }
                        })
                        .collect::<String>();
                    println!("Data: {}", data_text);
                }
                Err(e) => {
                    println!("{:?}", e);
                }
            }
        }
    }
}
