use std::io;

fn main(){
    println!("=== Rust CLI Calculator ===");
    println!("使い方: 数値1 演算子 数値2 の形式で入力してください");
    println!("例: 5 + 3");
    println!("終了するには 'quit'と入力してください。\n");

    loop{
        print!("計算式を入力: ");
        io::Write::flush(&mut io::stdout()).unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input){
            Ok(_) => {
                let trimmed_input = input.trim();

                if trimmed_input == "quit"{
                    println!("電卓を終了します。");
                    break;
                }

                // 入力をパース
                match parse_and_calculate(trimmed_input){
                    Ok(result) => println!("結果: {}", result),
                    Err(error) => println!("エラー: {}", error),
                }
            }
            Err(error) => println!("入力読み込みエラー: {}", error),
        }
        
        println!(); // 空行
    }
}


fn parse_and_calculate(input: &str) -> Result<f64, String>{
    // スペースで分割
    let parts: Vec<&str> = input.split_whitespace().collect();

    // 正確に3つのパーツになっているかチェック
    if parts.len() != 3{
        return Err("入力形式が正しくありません".to_string());
    }

    // 数値をパース
    let num1: f64 = parts[0].parse()
        .map_err(|_| format!("'{}'は有効な数値ではありません", parts[0]))?;
    
    let operator = parts[1];
    
    let num2: f64 = parts[2].parse()
        .map_err(|_| format!("'{}'は有効な数値ではありません", parts[2]))?;
    
    // 計算を実行
    calculate(num1, operator, num2)
}

fn calculate(num1: f64, operator: &str, num2: f64) -> Result<f64, String> {
    match operator {
        "+" => Ok(num1 + num2),
        "-" => Ok(num1 - num2),
        "*" => Ok(num1 * num2),
        "/" => {
            if num2 == 0.0 {
                Err("ゼロで割ることはできません".to_string())
            } else {
                Ok(num1 / num2)
            }
        }
        _ => Err(format!("未対応の演算子: '{}'. 使用可能: +, -, *, /", operator))
    }
}