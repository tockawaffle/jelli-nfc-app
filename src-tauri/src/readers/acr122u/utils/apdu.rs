use pcsc::Transaction;

use crate::readers::acr122u::utils::errors::{ReaderError, Result};

pub fn transmit_check_status<'a>(
    tx: &'a Transaction<'a>,
    operation: &'static str,
    cmd: &'a [u8],
    resp_buf: &'a mut [u8],
) -> Result<&'a [u8]> {
    let response = tx.transmit(cmd, resp_buf).map_err(ReaderError::PcscError)?;
    if response.len() < 2 {
        return Err(ReaderError::InvalidResponse { operation });
    }
    let sw1 = response[response.len() - 2];
    let sw2 = response[response.len() - 1];
    if sw1 != 0x90 || sw2 != 0x00 {
        return Err(ReaderError::ApduError {
            operation,
            sw1,
            sw2,
        });
    }
    Ok(&response[..response.len() - 2])
}
