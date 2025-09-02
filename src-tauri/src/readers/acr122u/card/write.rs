use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use pcsc::*;

use crate::readers::acr122u::card::utils::authenticate::{authenticate_14443_3, KeyType};
use crate::readers::acr122u::card::utils::keys::load_default_key_ff;
use crate::readers::acr122u::reader::util::wait_for_card_and_connect;
use crate::readers::acr122u::utils::apdu::transmit_check_status;
use crate::readers::acr122u::utils::errors::{ReaderError, Result};

/// Writes data to a specified block on a card.
///
/// # Arguments
///
/// * `ctx` - The PC/SC context.
/// * `reader` - The name of the reader.
/// * `block_number` - The block number to write to.
/// * `data` - The data to write.
/// * `block_size` - The size of each block (optional).
/// * `cancel_flag` - A flag to cancel the operation.
///
/// # Returns
///
/// * `Ok(true)` if the write operation is successful.
/// * `Err(ReaderError)` if an error occurs during the write operation.
///
/// # Errors
///
/// This function will return an error if:
/// * The reader name is invalid.
/// * The data length is not a multiple of the block size.
/// * The write operation fails.
/// * The card type is unsupported.
/// * The operation is canceled.
///
/// # Examples
///
/// ```
/// let (ctx, reader) = reader().unwrap();
/// let cancel_flag = Arc::new(AtomicBool::new(false));
/// let data = vec![0x01, 0x02, 0x03, 0x04];
/// let result = write_block(ctx, reader, 4, data, Some(16), &cancel_flag).await;
/// assert_eq!(result.unwrap(), true);
/// ```
pub(crate) async fn write_block(
    ctx: Context,
    reader: String,
    block_number: u16,
    data: Vec<u8>,
    block_size: Option<u16>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<bool> {
    // Default block size
    let block_size = block_size.unwrap_or(16);
    // Validate data length
    let data_len = data.len();
    if data_len == 0 || data_len % block_size as usize != 0 {
        return Err(ReaderError::CardError(
            "Data length must be a multiple of block size.".into(),
            Error::InvalidParameter,
        ));
    }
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
    // Write data in chunks
    let chunks = data_len / block_size as usize;
    for i in 0..chunks {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ReaderError::OperationCancelled("Write Card".into()));
        }
        let offset = i * block_size as usize;
        // Calculate block index, skipping sector trailers
        let mut block = block_number + i as u16;
        if block % 4 == 3 {
            block += 1;
        }
        // Authenticate for each block
        authenticate_14443_3(&tx, block as u8, KeyType::A)?;
        // Build and transmit write command
        let mut cmd = Vec::with_capacity(5 + block_size as usize);
        cmd.extend_from_slice(&[0xFF, 0xD6, 0x00, block as u8, block_size as u8]);
        cmd.extend_from_slice(&data[offset..offset + block_size as usize]);
        let mut buf = [0u8; 2];
        let _ = transmit_check_status(&tx, "update_binary", &cmd, &mut buf)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crate::readers::acr122u::card::write::write_block;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use crate::readers::acr122u::reader::connect::reader;

    #[tokio::test]
    async fn test_write_single() {
        let (ctx, reader) = reader().unwrap();
        let cancel_flag = Arc::new(AtomicBool::new(false));

        let mut buffer = vec![0; 16];
        let data = "Teste".to_string();
        let data_len = data.len();
        let copy_len = std::cmp::min(data_len, buffer.len());
        buffer[..copy_len].copy_from_slice(&data.as_bytes()[..copy_len]);

        let result = write_block(ctx, reader, 4, buffer, Option::from(16), &cancel_flag)
            .await
            .unwrap_or_else(|e| panic!("{:?}", e));

        assert_eq!(result, true);
    }

    #[tokio::test]
    async fn test_write_multiple() {
        // Block 4
        let mut block_four = vec![0; 16];
        let block_four_data = "123456789123456";
        let block_four_data_len = block_four_data.len();
        let block_four_copy_len = std::cmp::min(block_four_data_len, block_four.len());
        block_four[..block_four_copy_len]
            .copy_from_slice(&block_four_data.as_bytes()[..block_four_copy_len]);

        // Block 5
        let mut block_five = vec![0; 16];
        let block_five_data = "Nixyan";
        let block_five_data_len = block_five_data.len();
        let block_five_copy_len = std::cmp::min(block_five_data_len, block_five.len());
        block_five[..block_five_copy_len]
            .copy_from_slice(&block_five_data.as_bytes()[..block_five_copy_len]);

        // Block 6
        let mut block_six = vec![0; 16];
        let block_six_data = "Tockawaffle";
        let block_six_data_len = block_six_data.len();
        let block_six_copy_len = std::cmp::min(block_six_data_len, block_six.len());
        block_six[..block_six_copy_len]
            .copy_from_slice(&block_six_data.as_bytes()[..block_six_copy_len]);

        // Block 8
        let mut block_eight = vec![0; 16];
        let block_eight_data = "xxxxxxxxxxx";
        let block_eight_data_len = block_eight_data.len();
        let block_eight_copy_len = std::cmp::min(block_eight_data_len, block_eight.len());
        block_eight[..block_eight_copy_len]
            .copy_from_slice(&block_eight_data.as_bytes()[..block_eight_copy_len]);

        let (ctx, reader) = reader().unwrap();
        let cancel_flag = Arc::new(AtomicBool::new(false));

        let blocks = vec![
            (4, block_four),
            (5, block_five),
            (6, block_six),
            (8, block_eight),
        ];

        let mut commands = Vec::new();
        for (block_number, data) in blocks {
            commands.push(write_block(
                ctx.clone(),
                reader.clone(),
                block_number,
                data,
                Option::from(16),
                &cancel_flag,
            ));
        }

        let responses = futures::future::join_all(commands)
            .await
            .into_iter()
            .map(|c| c.map_err(|e| e))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        for response in responses {
            assert_eq!(response, true);
        }
    }
}
