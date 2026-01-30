# Syl Compiler

一个简单的Rust编译器，将Syl语言翻译成C语言。

## 功能特性

- 命令行式接受文件编译
- 支持将 `out x` 翻译为 `printf(x);`
- 支持类型映射，如 `i64` 翻译为 `long long`
- 使用正则表达式和映射表进行翻译
- 高性能文件读写，使用BufReader和BufWriter

## 如何使用

### 编译项目

```bash
cargo build --release
```

### 运行编译器

```bash
# 使用开发版本
cargo run <file.syl>

# 使用发布版本
./target/release/Rust7.exe <file.syl>
```

### 示例

#### 输入文件 (`1.syl`):

```syl
out "Hello, World!"
out 42
out x
```

#### 输出文件 (`1.c`):

```c
#include <stdio.h>

int main() {
printf("Hello, World!");
printf(42);
printf(x);
    return 0;
}
```

#### 类型映射示例 (`2.syl`):

```syl
i64 a = 42
out a

fn test() -> i64 {
    return 100
}
```

#### 输出文件 (`2.c`):

```c
#include <stdio.h>

int main() {
long long a = 42
printf(a);
fn test() -> long long {
        return 100
}
    return 0;
}
```

## 支持的特性

- **out 语句**: 翻译为 printf 函数调用
- **i64 类型**: 翻译为 long long 类型
- **基本语法**: 支持简单的变量声明和函数定义

## 项目结构

```
Rust7/
├── src/
│   └── main.rs          # 编译器核心代码
├── Cargo.toml           # 项目配置
├── README.md            # 本说明文件
├── 1.syl                # 测试文件
├── 2.syl                # 测试文件
├── 1.c                  # 生成的C文件
└── 2.c                  # 生成的C文件
```

## 技术实现

1. **映射表结构**: 使用嵌套的HashMap实现
2. **正则表达式**: 使用regex库进行模式匹配
3. **文件处理**: 使用BufReader和BufWriter进行高效读写
4. **命令行参数**: 使用std::env处理命令行参数

## 扩展指南

要添加新的关键字或类型映射，可以修改 `init_main_mapping` 和 `init_type_mapping` 函数：

1. **添加新关键字**: 在 `init_main_mapping` 函数中添加新的键值对
2. **添加新类型映射**: 在 `init_type_mapping` 函数中添加新的类型映射

## 注意事项

- 本编译器仅支持简单的Syl语言语法
- 生成的C代码可能需要手动调整以确保正确性
- 不支持复杂的语法结构和错误处理

## 许可证

MIT
