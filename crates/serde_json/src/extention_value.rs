use serde_json::Value;

pub trait Extention {
    fn get_type_as_str(value: &Value) -> &str;
}

impl Extention for Value {
    fn get_type_as_str(value: &Value) -> &str {
        match value {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Number(n) => {
                if n.is_i64() {
                    "i64"
                } else if n.is_u64() {
                    "u64"
                } else {
                    "f64"
                }
            }
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
        // zone copy-paste
        // match value {
        //     array => ,
        //     boolean => ,
        //     f64 => ,
        //     i64 => ,
        //     null => ,
        //     nubmer => ,
        //     object => ,
        //     string => ,
        //     u64 => ,
        //     _ => ,
        // };
    }
}
