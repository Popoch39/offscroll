use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

/// Frames whose timing can be in flight at once. A frame that finds no free slot goes unmeasured.
const SLOTS: u32 = 4;

const FREE: u8 = 0;
const WAITING: u8 = 1;
const READY: u8 = 2;
const FAILED: u8 = 3;

/// Measures how long the GPU works on each frame, without ever waiting for it.
#[derive(Debug)]
pub struct Timer {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    slots: Vec<Slot>,
    nanoseconds_per_tick: f64,
    latest: Option<Duration>,
}

#[derive(Debug)]
struct Slot {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    frame: u64,
}

const PAIR: u64 = 2 * wgpu::QUERY_SIZE as u64;
const STRIDE: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

impl Timer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Timer> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        Some(Timer {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("frame times"),
                ty: wgpu::QueryType::Timestamp,
                count: SLOTS * 2,
            }),
            resolved: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("frame times"),
                size: STRIDE * u64::from(SLOTS),
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            slots: (0..SLOTS)
                .map(|_| Slot {
                    buffer: device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("frame time readback"),
                        size: PAIR,
                        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }),
                    state: Arc::new(AtomicU8::new(FREE)),
                    frame: 0,
                })
                .collect(),
            nanoseconds_per_tick: f64::from(queue.get_timestamp_period()),
            latest: None,
        })
    }

    pub fn free_slot(&self) -> Option<usize> {
        self.slots.iter().position(|s| s.state.load(Ordering::Acquire) == FREE)
    }

    pub fn writes(&self, slot: usize) -> wgpu::RenderPassTimestampWrites<'_> {
        let first = slot as u32 * 2;
        wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(first),
            end_of_pass_write_index: Some(first + 1),
        }
    }

    /// Call after the pass, before the submit.
    pub fn read_back(&mut self, encoder: &mut wgpu::CommandEncoder, slot: usize, frame: u64) {
        let first = slot as u32 * 2;
        let offset = STRIDE * slot as u64;
        encoder.resolve_query_set(&self.queries, first..first + 2, &self.resolved, offset);
        let s = &mut self.slots[slot];
        encoder.copy_buffer_to_buffer(&self.resolved, offset, &s.buffer, 0, PAIR);
        s.frame = frame;
        s.state.store(WAITING, Ordering::Release);
        let state = s.state.clone();
        encoder.map_buffer_on_submit(&s.buffer, wgpu::MapMode::Read, .., move |result| {
            state.store(if result.is_ok() { READY } else { FAILED }, Ordering::Release);
        });
    }

    /// Time of the most recent frame the GPU has finished.
    pub fn latest(&mut self) -> Option<Duration> {
        let finished = |s: &&Slot| s.state.load(Ordering::Acquire) >= READY;
        while let Some(slot) = self.slots.iter().filter(finished).min_by_key(|s| s.frame) {
            if slot.state.load(Ordering::Acquire) == READY {
                if let Ok(view) = slot.buffer.get_mapped_range(..) {
                    let ticks: &[u64] = bytemuck::cast_slice(&view);
                    let span = ticks[1].saturating_sub(ticks[0]) as f64 * self.nanoseconds_per_tick;
                    self.latest = Some(Duration::from_nanos(span as u64));
                }
                slot.buffer.unmap();
            }
            slot.state.store(FREE, Ordering::Release);
        }
        self.latest
    }
}
