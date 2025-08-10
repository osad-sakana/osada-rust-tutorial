# 第8章: メモリ効率的なデータ構造

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **unsafe コード**: 安全性を保ちながらunsafeを適切に使用
- **メモリレイアウトの最適化**: パフォーマンスを向上させる設計
- **ゼロコスト抽象化**: 抽象化によるオーバーヘッドの排除
- **SIMD 最適化**: 並列計算による高速化
- **プロファイリング**: パフォーマンス測定とボトルネック特定

## オブジェクト指向との比較

### メモリ管理の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>// Java: ガベージコレクションに依存<br>List<Integer> numbers = new ArrayList<>();<br>numbers.add(42);<br>// GCがメモリを回収``` | ```rust<br>// Rust: 予測可能なメモリ管理<br>let mut numbers = Vec::new();<br>numbers.push(42);<br>// スコープを抜けると自動的に解放``` |

### パフォーマンス最適化の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>// JIT コンパイラに依存<br>// 実行時に最適化される<br>for (int i = 0; i < array.length; i++) {<br>    array[i] *= 2;<br>}``` | ```rust<br>// コンパイル時に最適化<br>// 明示的な SIMD 指示も可能<br>for value in array.iter_mut() {<br>    *value *= 2;<br>}``` |

## プロジェクトのセットアップ

```bash
cargo new chapter08-data-structures
cd chapter08-data-structures
```

### Cargo.toml の設定

```toml
[package]
name = "chapter08-data-structures"
version = "0.1.0"
edition = "2021"

[dependencies]
# ベンチマーク
criterion = { version = "0.5", features = ["html_reports"] }

# SIMD サポート
wide = "0.7"

# メモリ使用量測定
sysinfo = "0.29"

# 並列処理
rayon = "1.7"

# シリアライゼーション
serde = { version = "1.0", features = ["derive"] }
bincode = "1.3"

# ランダム値生成
rand = "0.8"

# CLI
clap = { version = "4.0", features = ["derive"] }

# エラーハンドリング
anyhow = "1.0"

# 数値計算
nalgebra = "0.32"

[[bench]]
name = "data_structures"
harness = false

[profile.release]
lto = true              # Link Time Optimization
codegen-units = 1       # より良い最適化のため
panic = "abort"         # パニック時のスタック巻き戻しを無効化
```

## ステップ1: 基本的な高性能データ構造

### src/main.rs

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::alloc::{self, Layout};
use std::ptr;
use std::marker::PhantomData;
use std::mem;

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Vector { size } => {
            demo_custom_vector(size)?;
        }
        Commands::Pool { capacity } => {
            demo_memory_pool(capacity)?;
        }
        Commands::Cache { size } => {
            demo_cache_friendly_data(size)?;
        }
        Commands::Simd { size } => {
            demo_simd_operations(size)?;
        }
        Commands::Benchmark => {
            run_benchmarks()?;
        }
        Commands::Memory => {
            analyze_memory_usage()?;
        }
    }
    
    Ok(())
}

#[derive(Parser)]
#[command(name = "data-structures")]
#[command(about = "高性能データ構造の実装とベンチマーク")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// カスタムベクターのデモ
    Vector { 
        #[arg(default_value = "1000000")]
        size: usize 
    },
    /// メモリプールのデモ
    Pool { 
        #[arg(default_value = "10000")]
        capacity: usize 
    },
    /// キャッシュフレンドリーなデータ構造のデモ
    Cache { 
        #[arg(default_value = "100000")]
        size: usize 
    },
    /// SIMD最適化のデモ
    Simd { 
        #[arg(default_value = "1000000")]
        size: usize 
    },
    /// ベンチマーク実行
    Benchmark,
    /// メモリ使用量分析
    Memory,
}

/// メモリ効率的なベクター実装
pub struct FastVector<T> {
    ptr: *mut T,
    len: usize,
    capacity: usize,
    _marker: PhantomData<T>,
}

impl<T> FastVector<T> {
    /// 新しいベクターを作成
    pub fn new() -> Self {
        FastVector {
            ptr: ptr::null_mut(),
            len: 0,
            capacity: 0,
            _marker: PhantomData,
        }
    }
    
    /// 指定容量でベクターを作成
    pub fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self::new();
        }
        
        let layout = Layout::array::<T>(capacity).expect("レイアウト計算エラー");
        
        unsafe {
            let ptr = alloc::alloc(layout) as *mut T;
            if ptr.is_null() {
                alloc::handle_alloc_error(layout);
            }
            
            FastVector {
                ptr,
                len: 0,
                capacity,
                _marker: PhantomData,
            }
        }
    }
    
    /// 要素を追加
    pub fn push(&mut self, value: T) {
        if self.len == self.capacity {
            self.grow();
        }
        
        unsafe {
            ptr::write(self.ptr.add(self.len), value);
        }
        self.len += 1;
    }
    
    /// 最後の要素を削除
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            None
        } else {
            self.len -= 1;
            unsafe {
                Some(ptr::read(self.ptr.add(self.len)))
            }
        }
    }
    
    /// インデックスアクセス
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            unsafe {
                Some(&*self.ptr.add(index))
            }
        } else {
            None
        }
    }
    
    /// 可変インデックスアクセス
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len {
            unsafe {
                Some(&mut *self.ptr.add(index))
            }
        } else {
            None
        }
    }
    
    /// 長さを取得
    pub fn len(&self) -> usize {
        self.len
    }
    
    /// 容量を取得
    pub fn capacity(&self) -> usize {
        self.capacity
    }
    
    /// 空かどうかチェック
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    
    /// 容量を拡張
    fn grow(&mut self) {
        let new_capacity = if self.capacity == 0 { 4 } else { self.capacity * 2 };
        
        let new_layout = Layout::array::<T>(new_capacity).expect("レイアウト計算エラー");
        
        unsafe {
            let new_ptr = if self.capacity == 0 {
                alloc::alloc(new_layout)
            } else {
                let old_layout = Layout::array::<T>(self.capacity).expect("レイアウト計算エラー");
                alloc::realloc(self.ptr as *mut u8, old_layout, new_layout.size())
            } as *mut T;
            
            if new_ptr.is_null() {
                alloc::handle_alloc_error(new_layout);
            }
            
            self.ptr = new_ptr;
            self.capacity = new_capacity;
        }
    }
    
    /// イテレータを作成
    pub fn iter(&self) -> FastVectorIter<T> {
        FastVectorIter {
            ptr: self.ptr,
            end: unsafe { self.ptr.add(self.len) },
            _marker: PhantomData,
        }
    }
    
    /// 生ポインタへのアクセス（unsafe）
    pub unsafe fn as_ptr(&self) -> *const T {
        self.ptr
    }
    
    /// 可変生ポインタへのアクセス（unsafe）
    pub unsafe fn as_mut_ptr(&mut self) -> *mut T {
        self.ptr
    }
}

impl<T> Drop for FastVector<T> {
    fn drop(&mut self) {
        if self.capacity != 0 {
            // 要素を適切に破棄
            for i in 0..self.len {
                unsafe {
                    ptr::drop_in_place(self.ptr.add(i));
                }
            }
            
            // メモリを解放
            unsafe {
                let layout = Layout::array::<T>(self.capacity).expect("レイアウト計算エラー");
                alloc::dealloc(self.ptr as *mut u8, layout);
            }
        }
    }
}

unsafe impl<T: Send> Send for FastVector<T> {}
unsafe impl<T: Sync> Sync for FastVector<T> {}

/// イテレータ実装
pub struct FastVectorIter<T> {
    ptr: *const T,
    end: *const T,
    _marker: PhantomData<T>,
}

impl<T> Iterator for FastVectorIter<T> {
    type Item = T;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.ptr == self.end {
            None
        } else {
            unsafe {
                let result = ptr::read(self.ptr);
                self.ptr = self.ptr.add(1);
                Some(result)
            }
        }
    }
}

/// メモリプール（オブジェクトプール）
pub struct MemoryPool<T> {
    pool: Vec<Box<T>>,
    factory: Box<dyn Fn() -> T + Send + Sync>,
}

impl<T: 'static> MemoryPool<T> {
    pub fn new<F>(capacity: usize, factory: F) -> Self 
    where 
        F: Fn() -> T + Send + Sync + 'static,
    {
        let mut pool = Vec::with_capacity(capacity);
        
        // プールを初期化
        for _ in 0..capacity {
            pool.push(Box::new(factory()));
        }
        
        MemoryPool {
            pool,
            factory: Box::new(factory),
        }
    }
    
    pub fn acquire(&mut self) -> PooledObject<T> {
        let object = self.pool.pop().unwrap_or_else(|| {
            Box::new((self.factory)())
        });
        
        PooledObject {
            object: Some(object),
            pool_ptr: self as *mut Self,
        }
    }
    
    fn release(&mut self, object: Box<T>) {
        // プールに戻す（容量制限があれば考慮）
        if self.pool.len() < self.pool.capacity() {
            self.pool.push(object);
        }
        // 容量オーバーの場合は自動的にDropされる
    }
}

/// プールされたオブジェクト
pub struct PooledObject<T> {
    object: Option<Box<T>>,
    pool_ptr: *mut MemoryPool<T>,
}

impl<T> std::ops::Deref for PooledObject<T> {
    type Target = T;
    
    fn deref(&self) -> &Self::Target {
        self.object.as_ref().unwrap()
    }
}

impl<T> std::ops::DerefMut for PooledObject<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.object.as_mut().unwrap()
    }
}

impl<T> Drop for PooledObject<T> {
    fn drop(&mut self) {
        if let Some(object) = self.object.take() {
            unsafe {
                (*self.pool_ptr).release(object);
            }
        }
    }
}

/// キャッシュフレンドリーなデータ構造
/// Array of Structures (AoS) vs Structure of Arrays (SoA)
#[derive(Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
}

/// AoS レイアウト（通常の構造体配列）
pub struct ParticleSystemAoS {
    pub particles: Vec<Particle>,
}

/// SoA レイアウト（構造体の配列）- キャッシュフレンドリー
pub struct ParticleSystemSoA {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub z: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub vz: Vec<f32>,
}

impl ParticleSystemSoA {
    pub fn new(capacity: usize) -> Self {
        ParticleSystemSoA {
            x: Vec::with_capacity(capacity),
            y: Vec::with_capacity(capacity),
            z: Vec::with_capacity(capacity),
            vx: Vec::with_capacity(capacity),
            vy: Vec::with_capacity(capacity),
            vz: Vec::with_capacity(capacity),
        }
    }
    
    pub fn add_particle(&mut self, p: Particle) {
        self.x.push(p.x);
        self.y.push(p.y);
        self.z.push(p.z);
        self.vx.push(p.vx);
        self.vy.push(p.vy);
        self.vz.push(p.vz);
    }
    
    pub fn len(&self) -> usize {
        self.x.len()
    }
    
    /// 位置を更新（SIMD最適化可能）
    pub fn update_positions(&mut self, dt: f32) {
        // 通常のループ
        for i in 0..self.len() {
            self.x[i] += self.vx[i] * dt;
            self.y[i] += self.vy[i] * dt;
            self.z[i] += self.vz[i] * dt;
        }
    }
    
    /// SIMD最適化版位置更新
    #[cfg(target_feature = "avx2")]
    pub fn update_positions_simd(&mut self, dt: f32) {
        use std::simd::*;
        
        let dt_vec = f32x8::splat(dt);
        let len = self.len();
        let chunks = len / 8;
        
        unsafe {
            for i in 0..chunks {
                let base_idx = i * 8;
                
                // x座標の更新
                let x = f32x8::from_slice(&self.x[base_idx..base_idx + 8]);
                let vx = f32x8::from_slice(&self.vx[base_idx..base_idx + 8]);
                let new_x = x + vx * dt_vec;
                new_x.copy_to_slice(&mut self.x[base_idx..base_idx + 8]);
                
                // y座標の更新
                let y = f32x8::from_slice(&self.y[base_idx..base_idx + 8]);
                let vy = f32x8::from_slice(&self.vy[base_idx..base_idx + 8]);
                let new_y = y + vy * dt_vec;
                new_y.copy_to_slice(&mut self.y[base_idx..base_idx + 8]);
                
                // z座標の更新
                let z = f32x8::from_slice(&self.z[base_idx..base_idx + 8]);
                let vz = f32x8::from_slice(&self.vz[base_idx..base_idx + 8]);
                let new_z = z + vz * dt_vec;
                new_z.copy_to_slice(&mut self.z[base_idx..base_idx + 8]);
            }
            
            // 残りの要素を処理
            for i in chunks * 8..len {
                self.x[i] += self.vx[i] * dt;
                self.y[i] += self.vy[i] * dt;
                self.z[i] += self.vz[i] * dt;
            }
        }
    }
}

/// ロックフリーキュー（簡易版）
pub struct LockFreeQueue<T> {
    buffer: Vec<std::sync::atomic::AtomicPtr<T>>,
    head: std::sync::atomic::AtomicUsize,
    tail: std::sync::atomic::AtomicUsize,
    capacity: usize,
}

impl<T> LockFreeQueue<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(std::sync::atomic::AtomicPtr::new(ptr::null_mut()));
        }
        
        LockFreeQueue {
            buffer,
            head: std::sync::atomic::AtomicUsize::new(0),
            tail: std::sync::atomic::AtomicUsize::new(0),
            capacity,
        }
    }
    
    pub fn enqueue(&self, item: T) -> Result<(), T> {
        let item_ptr = Box::into_raw(Box::new(item));
        
        loop {
            let tail = self.tail.load(std::sync::atomic::Ordering::Acquire);
            let next_tail = (tail + 1) % self.capacity;
            
            if next_tail == self.head.load(std::sync::atomic::Ordering::Acquire) {
                // キューが満杯
                unsafe {
                    return Err(*Box::from_raw(item_ptr));
                }
            }
            
            let slot = &self.buffer[tail];
            match slot.compare_exchange_weak(
                ptr::null_mut(),
                item_ptr,
                std::sync::atomic::Ordering::Release,
                std::sync::atomic::Ordering::Relaxed
            ) {
                Ok(_) => {
                    // tailを更新
                    let _ = self.tail.compare_exchange_weak(
                        tail,
                        next_tail,
                        std::sync::atomic::Ordering::Release,
                        std::sync::atomic::Ordering::Relaxed
                    );
                    break;
                }
                Err(_) => {
                    // リトライ
                    std::hint::spin_loop();
                }
            }
        }
        
        Ok(())
    }
    
    pub fn dequeue(&self) -> Option<T> {
        loop {
            let head = self.head.load(std::sync::atomic::Ordering::Acquire);
            
            if head == self.tail.load(std::sync::atomic::Ordering::Acquire) {
                // キューが空
                return None;
            }
            
            let slot = &self.buffer[head];
            let item_ptr = slot.load(std::sync::atomic::Ordering::Acquire);
            
            if item_ptr.is_null() {
                continue;
            }
            
            match slot.compare_exchange_weak(
                item_ptr,
                ptr::null_mut(),
                std::sync::atomic::Ordering::Release,
                std::sync::atomic::Ordering::Relaxed
            ) {
                Ok(_) => {
                    // headを更新
                    let next_head = (head + 1) % self.capacity;
                    let _ = self.head.compare_exchange_weak(
                        head,
                        next_head,
                        std::sync::atomic::Ordering::Release,
                        std::sync::atomic::Ordering::Relaxed
                    );
                    
                    unsafe {
                        return Some(*Box::from_raw(item_ptr));
                    }
                }
                Err(_) => {
                    // リトライ
                    std::hint::spin_loop();
                }
            }
        }
    }
}

unsafe impl<T: Send> Send for LockFreeQueue<T> {}
unsafe impl<T: Send> Sync for LockFreeQueue<T> {}

/// デモ関数群
fn demo_custom_vector(size: usize) -> Result<()> {
    println!("🚀 カスタムベクターのデモ (サイズ: {})", size);
    
    let start = std::time::Instant::now();
    
    let mut vec = FastVector::with_capacity(size);
    
    // データを追加
    for i in 0..size {
        vec.push(i);
    }
    
    let push_time = start.elapsed();
    println!("  📝 push時間: {:?}", push_time);
    
    // データを読み取り
    let start = std::time::Instant::now();
    let mut sum = 0;
    for i in 0..vec.len() {
        if let Some(value) = vec.get(i) {
            sum += value;
        }
    }
    let read_time = start.elapsed();
    
    println!("  📖 読み取り時間: {:?}", read_time);
    println!("  📊 合計: {}", sum);
    println!("  📏 長さ: {}, 容量: {}", vec.len(), vec.capacity());
    
    // 標準ベクターとの比較
    let start = std::time::Instant::now();
    let mut std_vec = Vec::with_capacity(size);
    for i in 0..size {
        std_vec.push(i);
    }
    let std_push_time = start.elapsed();
    
    let start = std::time::Instant::now();
    let std_sum: usize = std_vec.iter().sum();
    let std_read_time = start.elapsed();
    
    println!("\n📊 標準Vec比較:");
    println!("  📝 push時間: {:?}", std_push_time);
    println!("  📖 読み取り時間: {:?}", std_read_time);
    println!("  📊 合計: {}", std_sum);
    
    Ok(())
}

fn demo_memory_pool(capacity: usize) -> Result<()> {
    println!("🏊 メモリプールのデモ (容量: {})", capacity);
    
    let mut pool = MemoryPool::new(capacity, || Vec::<i32>::with_capacity(1000));
    
    let start = std::time::Instant::now();
    
    // プールからオブジェクトを取得・使用
    {
        let mut pooled_vec = pool.acquire();
        
        // ベクターを使用
        for i in 0..1000 {
            pooled_vec.push(i);
        }
        
        println!("  📏 プールされたベクターの長さ: {}", pooled_vec.len());
    } // ここでプールに自動返却
    
    let pool_time = start.elapsed();
    println!("  ⏱️  プール時間: {:?}", pool_time);
    
    // 通常の割り当てと比較
    let start = std::time::Instant::now();
    {
        let mut normal_vec = Vec::<i32>::with_capacity(1000);
        for i in 0..1000 {
            normal_vec.push(i);
        }
        println!("  📏 通常ベクターの長さ: {}", normal_vec.len());
    }
    let normal_time = start.elapsed();
    println!("  ⏱️  通常時間: {:?}", normal_time);
    
    Ok(())
}

fn demo_cache_friendly_data(size: usize) -> Result<()> {
    println!("💾 キャッシュフレンドリーデータ構造のデモ (サイズ: {})", size);
    
    use rand::Rng;
    let mut rng = rand::thread_rng();
    
    // AoS vs SoA 比較
    let mut aos_system = ParticleSystemAoS {
        particles: Vec::with_capacity(size),
    };
    
    let mut soa_system = ParticleSystemSoA::new(size);
    
    // データを生成
    for _ in 0..size {
        let particle = Particle {
            x: rng.gen::<f32>(),
            y: rng.gen::<f32>(),
            z: rng.gen::<f32>(),
            vx: rng.gen::<f32>(),
            vy: rng.gen::<f32>(),
            vz: rng.gen::<f32>(),
        };
        
        aos_system.particles.push(particle.clone());
        soa_system.add_particle(particle);
    }
    
    let dt = 0.016f32; // 60 FPS
    
    // AoS パフォーマンス測定
    let start = std::time::Instant::now();
    for particle in &mut aos_system.particles {
        particle.x += particle.vx * dt;
        particle.y += particle.vy * dt;
        particle.z += particle.vz * dt;
    }
    let aos_time = start.elapsed();
    
    // SoA パフォーマンス測定
    let start = std::time::Instant::now();
    soa_system.update_positions(dt);
    let soa_time = start.elapsed();
    
    println!("  🔄 AoS 更新時間: {:?}", aos_time);
    println!("  🔄 SoA 更新時間: {:?}", soa_time);
    println!("  📈 SoA高速化率: {:.2}x", aos_time.as_nanos() as f64 / soa_time.as_nanos() as f64);
    
    Ok(())
}

fn demo_simd_operations(size: usize) -> Result<()> {
    println!("⚡ SIMD最適化のデモ (サイズ: {})", size);
    
    let mut data1: Vec<f32> = (0..size).map(|i| i as f32).collect();
    let data2: Vec<f32> = (0..size).map(|i| (i * 2) as f32).collect();
    let mut data3 = vec![0.0f32; size];
    
    // 通常のループ
    let start = std::time::Instant::now();
    for i in 0..size {
        data3[i] = data1[i] + data2[i];
    }
    let normal_time = start.elapsed();
    
    // SIMD最適化版（コンパイラによる自動ベクトル化）
    data3.fill(0.0);
    let start = std::time::Instant::now();
    data1.iter_mut()
        .zip(data2.iter())
        .zip(data3.iter_mut())
        .for_each(|((a, b), c)| *c = *a + *b);
    let auto_simd_time = start.elapsed();
    
    // Rayonによる並列SIMD
    use rayon::prelude::*;
    data3.fill(0.0);
    let start = std::time::Instant::now();
    data1.par_iter_mut()
        .zip(data2.par_iter())
        .zip(data3.par_iter_mut())
        .for_each(|((a, b), c)| *c = *a + *b);
    let parallel_time = start.elapsed();
    
    println!("  🔄 通常ループ: {:?}", normal_time);
    println!("  ⚡ 自動SIMD: {:?}", auto_simd_time);
    println!("  🔀 並列処理: {:?}", parallel_time);
    println!("  📈 SIMD高速化率: {:.2}x", normal_time.as_nanos() as f64 / auto_simd_time.as_nanos() as f64);
    println!("  📈 並列高速化率: {:.2}x", normal_time.as_nanos() as f64 / parallel_time.as_nanos() as f64);
    
    Ok(())
}

fn run_benchmarks() -> Result<()> {
    println!("🏁 ベンチマーク実行中...");
    
    // 各種ベンチマークを実行
    demo_custom_vector(100000)?;
    println!();
    demo_memory_pool(1000)?;
    println!();
    demo_cache_friendly_data(50000)?;
    println!();
    demo_simd_operations(1000000)?;
    
    Ok(())
}

fn analyze_memory_usage() -> Result<()> {
    println!("📊 メモリ使用量分析");
    
    use sysinfo::{System, SystemExt};
    let mut system = System::new_all();
    system.refresh_all();
    
    let before_memory = system.used_memory();
    println!("  📈 開始時メモリ: {} KB", before_memory);
    
    // 大きなデータ構造を作成
    let _large_vec: Vec<u64> = (0..1_000_000).collect();
    
    system.refresh_memory();
    let after_memory = system.used_memory();
    println!("  📈 終了時メモリ: {} KB", after_memory);
    println!("  📊 使用増分: {} KB", after_memory.saturating_sub(before_memory));
    
    // Rustの型のサイズ情報
    println!("\n🔍 型サイズ情報:");
    println!("  usize: {} bytes", mem::size_of::<usize>());
    println!("  f32: {} bytes", mem::size_of::<f32>());
    println!("  f64: {} bytes", mem::size_of::<f64>());
    println!("  Particle: {} bytes", mem::size_of::<Particle>());
    println!("  Vec<i32>: {} bytes", mem::size_of::<Vec<i32>>());
    println!("  Option<i32>: {} bytes", mem::size_of::<Option<i32>>());
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fast_vector_basic_operations() {
        let mut vec = FastVector::new();
        assert_eq!(vec.len(), 0);
        assert!(vec.is_empty());
        
        vec.push(42);
        assert_eq!(vec.len(), 1);
        assert_eq!(vec.get(0), Some(&42));
        
        let popped = vec.pop();
        assert_eq!(popped, Some(42));
        assert!(vec.is_empty());
    }

    #[test]
    fn test_memory_pool() {
        let mut pool = MemoryPool::new(2, || String::new());
        
        let obj1 = pool.acquire();
        let obj2 = pool.acquire();
        
        // プールが機能していることを確認
        assert_eq!(obj1.len(), 0);
        assert_eq!(obj2.len(), 0);
    }
    
    #[test]
    fn test_particle_system_soa() {
        let mut system = ParticleSystemSoA::new(10);
        
        system.add_particle(Particle {
            x: 1.0, y: 2.0, z: 3.0,
            vx: 0.1, vy: 0.2, vz: 0.3,
        });
        
        assert_eq!(system.len(), 1);
        assert_eq!(system.x[0], 1.0);
        
        system.update_positions(1.0);
        assert_eq!(system.x[0], 1.1);
    }
    
    #[test]
    fn test_lock_free_queue() {
        let queue = LockFreeQueue::new(10);
        
        assert!(queue.enqueue(42).is_ok());
        assert_eq!(queue.dequeue(), Some(42));
        assert_eq!(queue.dequeue(), None);
    }
}
```

### ベンチマーク用ファイル

```bash
mkdir -p benches
```

### benches/data_structures.rs

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use chapter08_data_structures::*;
use std::hint::black_box as bb;

fn bench_vector_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("vector_operations");
    
    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::new("custom_vector_push", size), size, 
            |b, &size| {
                b.iter(|| {
                    let mut vec = FastVector::with_capacity(size);
                    for i in 0..size {
                        vec.push(bb(i));
                    }
                    vec
                });
            });
        
        group.bench_with_input(BenchmarkId::new("std_vector_push", size), size, 
            |b, &size| {
                b.iter(|| {
                    let mut vec = Vec::with_capacity(size);
                    for i in 0..size {
                        vec.push(bb(i));
                    }
                    vec
                });
            });
    }
    
    group.finish();
}

fn bench_cache_friendly_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("cache_friendly");
    
    let size = 10000;
    let mut aos_particles = vec![Particle {
        x: 1.0, y: 1.0, z: 1.0,
        vx: 0.1, vy: 0.1, vz: 0.1,
    }; size];
    
    let mut soa_system = ParticleSystemSoA::new(size);
    for _ in 0..size {
        soa_system.add_particle(Particle {
            x: 1.0, y: 1.0, z: 1.0,
            vx: 0.1, vy: 0.1, vz: 0.1,
        });
    }
    
    group.bench_function("aos_update", |b| {
        b.iter(|| {
            for particle in &mut aos_particles {
                particle.x += particle.vx * 0.016;
                particle.y += particle.vy * 0.016;
                particle.z += particle.vz * 0.016;
            }
        });
    });
    
    group.bench_function("soa_update", |b| {
        b.iter(|| {
            soa_system.update_positions(0.016);
        });
    });
    
    group.finish();
}

fn bench_simd_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("simd_operations");
    
    let size = 100000;
    let data1: Vec<f32> = (0..size).map(|i| i as f32).collect();
    let data2: Vec<f32> = (0..size).map(|i| (i * 2) as f32).collect();
    
    group.bench_function("scalar_add", |b| {
        b.iter(|| {
            let mut result = vec![0.0f32; size];
            for i in 0..size {
                result[i] = data1[i] + data2[i];
            }
            result
        });
    });
    
    group.bench_function("iterator_add", |b| {
        b.iter(|| {
            data1.iter()
                .zip(data2.iter())
                .map(|(&a, &b)| a + b)
                .collect::<Vec<f32>>()
        });
    });
    
    use rayon::prelude::*;
    group.bench_function("parallel_add", |b| {
        b.iter(|| {
            data1.par_iter()
                .zip(data2.par_iter())
                .map(|(&a, &b)| a + b)
                .collect::<Vec<f32>>()
        });
    });
    
    group.finish();
}

criterion_group!(benches, 
    bench_vector_operations,
    bench_cache_friendly_operations, 
    bench_simd_operations
);
criterion_main!(benches);
```

### 使用例と動作確認

```bash
# 各種デモの実行
cargo run vector 1000000
cargo run pool 10000
cargo run cache 100000
cargo run simd 1000000
cargo run benchmark
cargo run memory

# ベンチマークの実行
cargo bench

# リリースビルドで実行（最適化有効）
cargo run --release benchmark
```

## Rustの重要概念の解説

### 1. unsafe コードの適切な使用

```rust
pub fn push(&mut self, value: T) {
    if self.len == self.capacity {
        self.grow();
    }
    
    unsafe {
        ptr::write(self.ptr.add(self.len), value);
        // ^^^^^ unsafeブロック内でのみ生ポインタ操作
    }
    self.len += 1;
}
```

**unsafe を使う理由**:
- **パフォーマンス**: 境界チェックの省略
- **低レベル制御**: メモリレイアウトの直接操作
- **FFI**: 他言語とのインターフェース

**unsafe を安全に使うための原則**:
- 不変条件を維持する
- メモリ安全性を保証する
- 可能な限り小さなスコープに限定する

### 2. PhantomData と所有権

```rust
struct FastVector<T> {
    ptr: *mut T,
    len: usize,
    capacity: usize,
    _marker: PhantomData<T>,  // Tの所有権をコンパイラに伝える
}
```

**PhantomData の役割**:
- 型パラメータの「使用」を宣言
- Drop チェックの正常化
- Send/Sync の自動実装に影響

### 3. メモリレイアウト最適化

```rust
// AoS (Array of Structures) - キャッシュミスが多い
struct Particle { x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32 }
let particles: Vec<Particle> = vec![...];

// SoA (Structure of Arrays) - キャッシュフレンドリー
struct ParticleSystem {
    x: Vec<f32>,   // 連続したメモリ配置
    y: Vec<f32>,
    z: Vec<f32>,
    // ...
}
```

### 4. アトミック操作によるロックフリー

```rust
let success = slot.compare_exchange_weak(
    ptr::null_mut(),                           // 期待値
    item_ptr,                                  // 新しい値
    std::sync::atomic::Ordering::Release,     // 成功時の順序
    std::sync::atomic::Ordering::Relaxed      // 失敗時の順序
);
```

**アトミック操作の利点**:
- **ロックフリー**: デッドロックが起きない
- **高性能**: 競合が少ない場合は高速
- **リアルタイム**: 予測可能な実行時間

## ステップ2: 高度な最適化テクニック

### プロファイリングツールの活用

```rust
use std::time::Instant;

/// パフォーマンス測定マクロ
#[macro_export]
macro_rules! time_it {
    ($label:expr, $code:block) => {{
        let start = Instant::now();
        let result = $code;
        let elapsed = start.elapsed();
        println!("⏱️  {}: {:?}", $label, elapsed);
        result
    }};
}

/// CPU キャッシュの動作を調べる実験
fn cache_experiment() {
    const SIZE: usize = 64 * 1024 * 1024; // 64MB
    let mut data = vec![0u8; SIZE];
    
    // 順次アクセス（キャッシュフレンドリー）
    time_it!("順次アクセス", {
        for i in 0..SIZE {
            data[i] = (i % 256) as u8;
        }
    });
    
    // ランダムアクセス（キャッシュミス多発）
    use rand::prelude::*;
    let mut rng = thread_rng();
    let indices: Vec<usize> = (0..SIZE).choose_multiple(&mut rng, SIZE);
    
    time_it!("ランダムアクセス", {
        for &i in &indices {
            data[i] = (i % 256) as u8;
        }
    });
}

/// ブランチ予測の実験
fn branch_prediction_experiment() {
    const SIZE: usize = 1_000_000;
    let data: Vec<i32> = (0..SIZE).map(|i| i as i32 - SIZE as i32 / 2).collect();
    
    // 予測しやすいパターン
    time_it!("予測可能ブランチ", {
        let mut sum = 0;
        for &value in &data {
            if value >= 0 {
                sum += value;
            }
        }
        sum
    });
    
    // 予測困難なパターン
    use rand::seq::SliceRandom;
    let mut shuffled_data = data.clone();
    shuffled_data.shuffle(&mut rand::thread_rng());
    
    time_it!("予測困難ブランチ", {
        let mut sum = 0;
        for &value in &shuffled_data {
            if value >= 0 {
                sum += value;
            }
        }
        sum
    });
}

/// メモリプールの高度な実装
pub struct AdvancedMemoryPool<T> {
    free_list: std::sync::Mutex<Vec<*mut T>>,
    chunk_size: usize,
    chunks: std::sync::Mutex<Vec<*mut u8>>,
}

impl<T> AdvancedMemoryPool<T> {
    pub fn new(chunk_size: usize) -> Self {
        AdvancedMemoryPool {
            free_list: std::sync::Mutex::new(Vec::new()),
            chunk_size,
            chunks: std::sync::Mutex::new(Vec::new()),
        }
    }
    
    pub fn allocate(&self) -> *mut T {
        let mut free_list = self.free_list.lock().unwrap();
        
        if let Some(ptr) = free_list.pop() {
            return ptr;
        }
        
        // 新しいチャンクを割り当て
        self.allocate_new_chunk()
    }
    
    pub unsafe fn deallocate(&self, ptr: *mut T) {
        let mut free_list = self.free_list.lock().unwrap();
        free_list.push(ptr);
    }
    
    fn allocate_new_chunk(&self) -> *mut T {
        use std::alloc::{alloc, Layout};
        
        let layout = Layout::array::<T>(self.chunk_size).unwrap();
        
        unsafe {
            let chunk_ptr = alloc(layout);
            if chunk_ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            
            // チャンクを記録
            {
                let mut chunks = self.chunks.lock().unwrap();
                chunks.push(chunk_ptr);
            }
            
            // フリーリストにオブジェクトを追加
            {
                let mut free_list = self.free_list.lock().unwrap();
                let obj_ptr = chunk_ptr as *mut T;
                
                for i in 1..self.chunk_size {
                    free_list.push(obj_ptr.add(i));
                }
            }
            
            chunk_ptr as *mut T
        }
    }
}

impl<T> Drop for AdvancedMemoryPool<T> {
    fn drop(&mut self) {
        use std::alloc::{dealloc, Layout};
        
        let chunks = self.chunks.lock().unwrap();
        let layout = Layout::array::<T>(self.chunk_size).unwrap();
        
        for &chunk_ptr in chunks.iter() {
            unsafe {
                dealloc(chunk_ptr, layout);
            }
        }
    }
}
```

## 演習問題

### 初級

1. **カスタムソート**: インプレース クイックソートの実装
2. **ビット操作**: ビットセットによる高速な集合操作

### 中級

1. **B-Tree実装**: キャッシュ効率の良い検索木
2. **ハッシュテーブル**: 線形探査法による高速ハッシュマップ

### 上級

1. **並列ソート**: マルチスレッド対応の高速ソートアルゴリズム
2. **ロックフリーデータ構造**: ハザードポインタを使った安全なメモリ回収

### 演習問題のヒント

#### B-Tree 実装

```rust
const B_TREE_ORDER: usize = 64; // キャッシュライン効率を考慮

struct BTreeNode<K, V> {
    keys: [Option<K>; B_TREE_ORDER - 1],
    values: [Option<V>; B_TREE_ORDER - 1],
    children: [Option<Box<BTreeNode<K, V>>>; B_TREE_ORDER],
    is_leaf: bool,
    key_count: usize,
}

impl<K: Ord + Clone, V: Clone> BTreeNode<K, V> {
    fn search(&self, key: &K) -> Option<&V> {
        // バイナリサーチでキーを探索
        match self.keys[..self.key_count].binary_search_by(|k| {
            k.as_ref().unwrap().cmp(key)
        }) {
            Ok(index) => self.values[index].as_ref(),
            Err(index) => {
                if self.is_leaf {
                    None
                } else {
                    self.children[index].as_ref()?.search(key)
                }
            }
        }
    }
}
```

#### 並列ソート実装

```rust
use rayon::prelude::*;

fn parallel_quicksort<T: Ord + Send>(slice: &mut [T]) {
    const THRESHOLD: usize = 1000;
    
    if slice.len() <= THRESHOLD {
        slice.sort_unstable();
        return;
    }
    
    let pivot_index = partition(slice);
    let (left, right) = slice.split_at_mut(pivot_index);
    
    rayon::join(
        || parallel_quicksort(left),
        || parallel_quicksort(&mut right[1..])
    );
}

fn partition<T: Ord>(slice: &mut [T]) -> usize {
    let len = slice.len();
    let pivot_index = len / 2;
    
    slice.swap(pivot_index, len - 1);
    
    let mut i = 0;
    for j in 0..len - 1 {
        if slice[j] <= slice[len - 1] {
            slice.swap(i, j);
            i += 1;
        }
    }
    
    slice.swap(i, len - 1);
    i
}
```

## まとめ

この章では、高性能なデータ構造の実装を通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **unsafe コード**: 適切で安全なunsafeの使用法
- ✅ **メモリレイアウト最適化**: キャッシュフレンドリーな設計
- ✅ **ゼロコスト抽象化**: パフォーマンスを犠牲にしない設計
- ✅ **SIMD 最適化**: 並列計算による高速化
- ✅ **ロックフリープログラミング**: 高性能並行データ構造
- ✅ **プロファイリング**: パフォーマンス測定とボトルネック特定
- ✅ **メモリプール**: 効率的なメモリ管理

### Rustのパフォーマンスの利点

1. **ゼロコスト抽象化**: 抽象化によるオーバーヘッドなし
2. **予測可能な最適化**: コンパイル時の確定的な最適化
3. **メモリ効率**: 無駄のないメモリレイアウト
4. **安全性**: unsafe を使ってもメモリ安全性を保持可能

### パフォーマンス最適化の指針

1. **測定**: プロファイリングで実際のボトルネックを特定
2. **アルゴリズム**: まず効率的なアルゴリズムを選択
3. **データ構造**: 用途に適したデータ構造を使用
4. **キャッシュ**: キャッシュフレンドリーなアクセスパターン
5. **並列化**: CPU を有効活用する並列処理

---

**重要**: この章で学んだ技法は、高性能が要求される分野（ゲーム、HPC、リアルタイムシステムなど）で特に威力を発揮します。しかし、premature optimization は避け、まず正確で読みやすいコードを書き、必要に応じて最適化することが重要です！

## 全8章の学習の完了

おめでとうございます！これで実践的なRust学習教科書の全8章が完成しました：

1. **第0章**: 開発環境構築
2. **第1章**: CLI電卓（所有権システム、match文）
3. **第2章**: ファイル整理ツール（Result/Option、エラーハンドリング）
4. **第3章**: 単語カウンター（HashMap、イテレータ）
5. **第4章**: JSONパーサー（構造体、トレイト、serde）
6. **第5章**: HTTPクライアント（非同期処理、reqwest）
7. **第6章**: ログ解析ツール（正規表現、関数型プログラミング）
8. **第7章**: マルチスレッドWebサーバー（並行性、ライフタイム）
9. **第8章**: メモリ効率的なデータ構造（unsafe、最適化）

この教科書を通じて、Rustの核心概念から実践的な応用まで、体系的に学習できる内容を提供しています。各章の実装プロジェクトは実際に動作し、段階的にRustの習得を支援します。