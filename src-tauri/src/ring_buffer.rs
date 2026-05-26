use std::sync::Arc;
use parking_lot::Mutex;
use log::{debug, warn};

#[derive(Debug)]
pub struct RingBuffer {
    buffer: Mutex<RingBufferInner>,
    capacity: usize,
}

#[derive(Debug)]
struct RingBufferInner {
    data: Vec<f32>,
    read_pos: usize,
    write_pos: usize,
    available: usize,
    underrun_count: u64,
    total_written: u64,
    total_read: u64,
}

impl RingBuffer {
    pub fn new(capacity_samples: usize) -> Self {
        let capacity = capacity_samples.next_power_of_two();
        Self {
            buffer: Mutex::new(RingBufferInner {
                data: vec![0.0; capacity],
                read_pos: 0,
                write_pos: 0,
                available: 0,
                underrun_count: 0,
                total_written: 0,
                total_read: 0,
            }),
            capacity,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn available(&self) -> usize {
        self.buffer.lock().available
    }

    pub fn free_space(&self) -> usize {
        self.capacity - self.available()
    }

    pub fn underrun_count(&self) -> u64 {
        self.buffer.lock().underrun_count
    }

    pub fn reset(&self) {
        let mut inner = self.buffer.lock();
        inner.data.fill(0.0);
        inner.read_pos = 0;
        inner.write_pos = 0;
        inner.available = 0;
        inner.underrun_count = 0;
        inner.total_written = 0;
        inner.total_read = 0;
    }

    pub fn write(&self, samples: &[f32]) -> usize {
        let mut inner = self.buffer.lock();
        let free = self.capacity - inner.available;
        let write_len = samples.len().min(free);

        if write_len == 0 {
            return 0;
        }

        let first_chunk_len = (self.capacity - inner.write_pos).min(write_len);
        inner.data[inner.write_pos..inner.write_pos + first_chunk_len]
            .copy_from_slice(&samples[..first_chunk_len]);

        if first_chunk_len < write_len {
            let second_chunk_len = write_len - first_chunk_len;
            inner.data[..second_chunk_len]
                .copy_from_slice(&samples[first_chunk_len..write_len]);
        }

        inner.write_pos = (inner.write_pos + write_len) & (self.capacity - 1);
        inner.available += write_len;
        inner.total_written += write_len as u64;

        if write_len < samples.len() {
            debug!(
                "RingBuffer overflow: dropped {} samples (free: {})",
                samples.len() - write_len,
                free
            );
        }

        write_len
    }

    pub fn read(&self, out: &mut [f32]) -> usize {
        let mut inner = self.buffer.lock();
        let available = inner.available;
        let read_len = out.len().min(available);

        if read_len == 0 {
            inner.underrun_count += 1;
            if inner.underrun_count % 100 == 0 {
                warn!(
                    "RingBuffer underrun detected (count: {}), filling with silence",
                    inner.underrun_count
                );
            }
            out.fill(0.0);
            return 0;
        }

        let first_chunk_len = (self.capacity - inner.read_pos).min(read_len);
        out[..first_chunk_len]
            .copy_from_slice(&inner.data[inner.read_pos..inner.read_pos + first_chunk_len]);

        if first_chunk_len < read_len {
            let second_chunk_len = read_len - first_chunk_len;
            out[first_chunk_len..read_len]
                .copy_from_slice(&inner.data[..second_chunk_len]);
        }

        inner.read_pos = (inner.read_pos + read_len) & (self.capacity - 1);
        inner.available -= read_len;
        inner.total_read += read_len as u64;

        if read_len < out.len() {
            out[read_len..].fill(0.0);
            inner.underrun_count += 1;
        }

        read_len
    }

    pub fn fill_silence(&self, num_samples: usize) {
        let silence = vec![0.0; num_samples];
        self.write(&silence);
    }

    pub fn stats(&self) -> RingBufferStats {
        let inner = self.buffer.lock();
        RingBufferStats {
            capacity: self.capacity,
            available: inner.available,
            free: self.capacity - inner.available,
            underrun_count: inner.underrun_count,
            total_written: inner.total_written,
            total_read: inner.total_read,
            utilization: inner.available as f32 / self.capacity as f32,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RingBufferStats {
    pub capacity: usize,
    pub available: usize,
    pub free: usize,
    pub underrun_count: u64,
    pub total_written: u64,
    pub total_read: u64,
    pub utilization: f32,
}

impl std::fmt::Display for RingBufferStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "RingBuffer(cap={}, avail={}, free={}, underruns={}, util={:.1}%)",
            self.capacity,
            self.available,
            self.free,
            self.underrun_count,
            self.utilization * 100.0
        )
    }
}

pub type SharedRingBuffer = Arc<RingBuffer>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_read_write() {
        let rb = RingBuffer::new(8);
        assert_eq!(rb.capacity(), 8);

        let written = rb.write(&[1.0, 2.0, 3.0]);
        assert_eq!(written, 3);
        assert_eq!(rb.available(), 3);

        let mut out = [0.0; 3];
        let read = rb.read(&mut out);
        assert_eq!(read, 3);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert_eq!(rb.available(), 0);
    }

    #[test]
    fn test_wrap_around() {
        let rb = RingBuffer::new(8);
        rb.write(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);

        let mut out = [0.0; 4];
        rb.read(&mut out);
        assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);

        rb.write(&[7.0, 8.0, 9.0, 10.0, 11.0]);
        assert_eq!(rb.available(), 7);

        let mut out2 = [0.0; 7];
        rb.read(&mut out2);
        assert_eq!(out2, [5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0]);
    }

    #[test]
    fn test_underrun_fill_silence() {
        let rb = RingBuffer::new(8);
        let mut out = [0.0; 4];
        let read = rb.read(&mut out);
        assert_eq!(read, 0);
        assert_eq!(out, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(rb.underrun_count(), 1);
    }

    #[test]
    fn test_overflow() {
        let rb = RingBuffer::new(4);
        let written = rb.write(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(written, 4);
        assert_eq!(rb.available(), 4);
    }

    #[test]
    fn test_partial_read_fill_silence() {
        let rb = RingBuffer::new(8);
        rb.write(&[1.0, 2.0]);

        let mut out = [0.0; 4];
        let read = rb.read(&mut out);
        assert_eq!(read, 2);
        assert_eq!(out, [1.0, 2.0, 0.0, 0.0]);
    }

    #[test]
    fn test_reset() {
        let rb = RingBuffer::new(8);
        rb.write(&[1.0, 2.0, 3.0]);
        let mut out = [0.0; 1];
        rb.read(&mut out);

        rb.reset();
        assert_eq!(rb.available(), 0);
        assert_eq!(rb.underrun_count(), 0);

        let mut out2 = [0.0; 4];
        let read = rb.read(&mut out2);
        assert_eq!(read, 0);
        assert_eq!(out2, [0.0, 0.0, 0.0, 0.0]);
    }
}
