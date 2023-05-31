use alloc::vec::Vec;
use lazy_static::lazy_static;
use crate::mm::address::{PhysPageNum, PhysAddr};
use crate::config::MEMORY_END;
use crate::sync::UPSafeCell;

extern "C" {
    fn ekernel();
}

// 物理页帧管理器, 它管理了 ekernel(操作系统使用的内存结束位置) 到 MEMORY_END(最大的可用的物理内存地址)所有的内存, 这部分内存是给用户用的
// current, end 这个区间表示此前从未被分配过的页
// recycled 表示之前被分配过, 但是已经被回收可以再利用的页
pub struct StackFrameAllocator {
    current: usize,
    end: usize,
    recycled: Vec<usize>,
}

impl StackFrameAllocator {
    fn from(l: PhysPageNum, r: PhysPageNum) -> Self {
        Self {
            current: l.0,
            end: r.0,
            recycled: Vec::new(),
        }
    }
}

impl StackFrameAllocator {
    // 从分配器中, 找到一个空闲页(它可能之前从未分配过, 或者之前被分配但是已经被回收的完好页)
    fn alloc(&mut self) -> Option<PhysPageNum> {
        if let Some(ppn) = self.recycled.pop() {
            Some(ppn.into())
        } else if self.current == self.end {
            None
        } else {
            self.current += 1;
            Some((self.current - 1).into())
        }
    }

    // 回收一个页, 为了防止二次回收, 我们这里直接panic
    fn dealloc(&mut self, ppn: PhysPageNum) {
        let ppn = ppn.0;
        // 防止被二次回收
        if ppn >= self.current || self.recycled.iter().any(|&v| v == ppn) {
            panic!("Frame ppn={:#x} has not been allocated!", ppn);
        }
        // 校验完毕, 把这个页, 还给管理器
        self.recycled.push(ppn);
    }
}

lazy_static! {
    pub static ref FRAME_ALLOCATOR: UPSafeCell<StackFrameAllocator> = unsafe {
        // 这里我们只要完整的页, 舍去开头和结尾一些碎片
        UPSafeCell::new(StackFrameAllocator::from(PhysAddr::from(ekernel as usize).ceil(), PhysAddr::from(MEMORY_END).floor()))
    };
}

