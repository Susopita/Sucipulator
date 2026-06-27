use crate::errors::SimError;

/// Decoupled interface representing CPU memory.
/// This allows different backing storages, MMIO, or virtualization.
pub trait Memory {
    /// Reads a single byte (8 bits) from the given address.
    fn read_u8(&self, addr: u32) -> Result<u8, SimError>;
    /// Reads a half-word (16 bits) in little-endian from the given address.
    fn read_u16(&self, addr: u32) -> Result<u16, SimError>;
    /// Reads a word (32 bits) in little-endian from the given address.
    fn read_u32(&self, addr: u32) -> Result<u32, SimError>;

    /// Writes a single byte (8 bits) to the given address.
    fn write_u8(&mut self, addr: u32, val: u8) -> Result<(), SimError>;
    /// Writes a half-word (16 bits) in little-endian to the given address.
    fn write_u16(&mut self, addr: u32, val: u16) -> Result<(), SimError>;
    /// Writes a word (32 bits) in little-endian to the given address.
    fn write_u32(&mut self, addr: u32, val: u32) -> Result<(), SimError>;
}

/// A flat, contiguous byte-array representing little-endian RAM.
pub struct FlatMemory {
    data: Vec<u8>,
}

impl FlatMemory {
    /// Creates a new flat RAM array of the specified size in bytes, initialized to zero.
    pub fn new(size: usize) -> Self {
        Self {
            data: vec![0; size],
        }
    }

    /// Loads binary data (instructions or static data) into the RAM at a specific offset.
    pub fn load_binary(&mut self, offset: u32, binary: &[u8]) -> Result<(), SimError> {
        let start = offset as usize;
        let end = start + binary.len();
        if end <= self.data.len() {
            self.data[start..end].copy_from_slice(binary);
            Ok(())
        } else {
            Err(SimError::StoreAccessFault(offset))
        }
    }

    /// Gets the total capacity of the memory in bytes.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Checks if the memory is empty (always false unless size is 0).
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Memory for FlatMemory {
    fn read_u8(&self, addr: u32) -> Result<u8, SimError> {
        let idx = addr as usize;
        if idx < self.data.len() {
            Ok(self.data[idx])
        } else {
            Err(SimError::LoadAccessFault(addr))
        }
    }

    fn read_u16(&self, addr: u32) -> Result<u16, SimError> {
        let idx = addr as usize;
        // Check bounds (requires 2 bytes)
        if idx + 1 < self.data.len() {
            let bytes = [self.data[idx], self.data[idx + 1]];
            Ok(u16::from_le_bytes(bytes))
        } else {
            Err(SimError::LoadAccessFault(addr))
        }
    }

    fn read_u32(&self, addr: u32) -> Result<u32, SimError> {
        let idx = addr as usize;
        // Check bounds (requires 4 bytes)
        if idx + 3 < self.data.len() {
            let bytes = [
                self.data[idx],
                self.data[idx + 1],
                self.data[idx + 2],
                self.data[idx + 3],
            ];
            Ok(u32::from_le_bytes(bytes))
        } else {
            Err(SimError::LoadAccessFault(addr))
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) -> Result<(), SimError> {
        let idx = addr as usize;
        if idx < self.data.len() {
            self.data[idx] = val;
            Ok(())
        } else {
            Err(SimError::StoreAccessFault(addr))
        }
    }

    fn write_u16(&mut self, addr: u32, val: u16) -> Result<(), SimError> {
        let idx = addr as usize;
        if idx + 1 < self.data.len() {
            let bytes = val.to_le_bytes();
            self.data[idx] = bytes[0];
            self.data[idx + 1] = bytes[1];
            Ok(())
        } else {
            Err(SimError::StoreAccessFault(addr))
        }
    }

    fn write_u32(&mut self, addr: u32, val: u32) -> Result<(), SimError> {
        let idx = addr as usize;
        if idx + 3 < self.data.len() {
            let bytes = val.to_le_bytes();
            self.data[idx] = bytes[0];
            self.data[idx + 1] = bytes[1];
            self.data[idx + 2] = bytes[2];
            self.data[idx + 3] = bytes[3];
            Ok(())
        } else {
            Err(SimError::StoreAccessFault(addr))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_write_le() {
        let mut mem = FlatMemory::new(1024);

        // Write/read u8
        mem.write_u8(10, 0xAB).unwrap();
        assert_eq!(mem.read_u8(10).unwrap(), 0xAB);

        // Write/read u16
        mem.write_u16(20, 0xCDEF).unwrap();
        assert_eq!(mem.read_u16(20).unwrap(), 0xCDEF);
        // Verify little-endian layout in memory: EF CD
        assert_eq!(mem.read_u8(20).unwrap(), 0xEF);
        assert_eq!(mem.read_u8(21).unwrap(), 0xCD);

        // Write/read u32
        mem.write_u32(30, 0x12345678).unwrap();
        assert_eq!(mem.read_u32(30).unwrap(), 0x12345678);
        // Verify little-endian layout: 78 56 34 12
        assert_eq!(mem.read_u8(30).unwrap(), 0x78);
        assert_eq!(mem.read_u8(31).unwrap(), 0x56);
        assert_eq!(mem.read_u8(32).unwrap(), 0x34);
        assert_eq!(mem.read_u8(33).unwrap(), 0x12);
    }

    #[test]
    fn test_load_binary() {
        let mut mem = FlatMemory::new(16);
        let bin = [1, 2, 3, 4];
        mem.load_binary(4, &bin).unwrap();
        assert_eq!(mem.read_u8(4).unwrap(), 1);
        assert_eq!(mem.read_u8(7).unwrap(), 4);

        // Load binary out of bounds
        assert!(mem.load_binary(14, &bin).is_err());
    }

    #[test]
    fn test_bounds_checking() {
        let mut mem = FlatMemory::new(16);

        // Valid boundary accesses
        assert!(mem.read_u8(15).is_ok());
        assert!(mem.write_u8(15, 0).is_ok());

        // Out of bounds accesses
        assert_eq!(mem.read_u8(16).unwrap_err(), SimError::LoadAccessFault(16));
        assert_eq!(
            mem.write_u8(16, 0).unwrap_err(),
            SimError::StoreAccessFault(16)
        );

        // Multi-byte access that crosses the boundary
        assert_eq!(mem.read_u16(15).unwrap_err(), SimError::LoadAccessFault(15));
        assert_eq!(
            mem.write_u16(15, 0).unwrap_err(),
            SimError::StoreAccessFault(15)
        );
        assert_eq!(mem.read_u32(13).unwrap_err(), SimError::LoadAccessFault(13));
        assert_eq!(
            mem.write_u32(13, 0).unwrap_err(),
            SimError::StoreAccessFault(13)
        );
    }
}
