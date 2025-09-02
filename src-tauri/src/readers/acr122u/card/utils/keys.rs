use pcsc::Transaction;

use crate::readers::acr122u::utils::apdu::transmit_check_status;
use crate::readers::acr122u::utils::errors::Result;

pub(crate) fn load_key(tx: &Transaction, key_number: u8, key: [u8; 6]) -> Result<()> {
    let mut cmd = [0u8; 5 + 6];
    cmd[0] = 0xFF;
    cmd[1] = 0x82;
    cmd[2] = 0x00; // key structure: volatile reader memory
    cmd[3] = key_number; // key number (00..01)
    cmd[4] = 0x06; // length
    cmd[5..].copy_from_slice(&key);
    let mut buf = [0u8; 2];
    let _ = transmit_check_status(tx, "load_key", &cmd, &mut buf)?;
    Ok(())
}

pub(crate) fn load_default_key_ff(tx: &Transaction) -> Result<()> {
    load_key(tx, 0x00, [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF])
}
