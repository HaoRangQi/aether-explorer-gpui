use crate::{Result, plugins::invalid};
use quick_xml::{Reader, events::Event};

pub(super) fn hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|c| c.is_ascii_hexdigit())
}

/// 只接受可独立渲染的静态几何，不支持资源引用、CSS、脚本或实体。
pub(super) fn validate(source: &str) -> Result<()> {
    if source.len() > 32 * 1024 {
        return Err(invalid("Icon SVG exceeds 32 KiB"));
    }
    let mut reader = Reader::from_str(source);
    let mut depth = 0usize;
    let mut root = false;
    let mut nodes = 0usize;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| invalid(format!("Invalid icon SVG: {e}")))?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(node) | Event::Empty(node) => {
                nodes += 1;
                if nodes > 512 || depth > 16 {
                    return Err(invalid("Icon SVG is too complex"));
                }
                let tag = node.name();
                let tag =
                    std::str::from_utf8(tag.as_ref()).map_err(|_| invalid("Invalid SVG tag"))?;
                if depth == 0 {
                    if root || tag != "svg" {
                        return Err(invalid("Icon requires one SVG root"));
                    }
                    root = true;
                } else if !matches!(
                    tag,
                    "g" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon"
                ) {
                    return Err(invalid("Unsupported icon SVG element"));
                }
                let mut view_box = false;
                for attr in node.attributes() {
                    let attr = attr.map_err(|_| invalid("Invalid SVG attribute"))?;
                    let name = std::str::from_utf8(attr.key.as_ref())
                        .map_err(|_| invalid("Invalid SVG attribute"))?;
                    let value = std::str::from_utf8(&attr.value)
                        .map_err(|_| invalid("Invalid SVG value"))?;
                    let valid = match name {
                        "xmlns" => tag == "svg" && value == "http://www.w3.org/2000/svg",
                        "viewBox" => {
                            view_box = true;
                            let values = numbers(value);
                            tag == "svg"
                                && values
                                    .as_ref()
                                    .is_some_and(|v| v.len() == 4 && v[2] > 0. && v[3] > 0.)
                        }
                        "fill" | "stroke" => value == "none" || hex_color(value),
                        "stroke-linecap" => matches!(value, "round" | "butt" | "square"),
                        "stroke-linejoin" => matches!(value, "round" | "miter" | "bevel"),
                        "fill-rule" => matches!(value, "nonzero" | "evenodd"),
                        "d" => {
                            !value.is_empty()
                                && value.bytes().all(|b| {
                                    b.is_ascii_digit()
                                        || b"MmZzLlHhVvCcSsQqTtAaEe.,+- \n\r\t".contains(&b)
                                })
                        }
                        "points" => numbers(value).is_some(),
                        "opacity" | "fill-opacity" | "stroke-opacity" => value
                            .parse::<f32>()
                            .is_ok_and(|v| v.is_finite() && (0. ..=1.).contains(&v)),
                        "x" | "y" | "x1" | "y1" | "x2" | "y2" | "cx" | "cy" | "r" | "rx" | "ry"
                        | "width" | "height" | "stroke-width" => value
                            .parse::<f32>()
                            .is_ok_and(|v| v.is_finite() && v.abs() <= 4096.),
                        _ => false,
                    };
                    if !valid {
                        return Err(invalid(format!("Unsupported icon SVG attribute {name}")));
                    }
                }
                if tag == "svg" && !view_box {
                    return Err(invalid("Icon SVG requires a positive viewBox"));
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::End(_) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| invalid("Invalid SVG nesting"))?;
            }
            Event::Text(text) if text.iter().all(u8::is_ascii_whitespace) => {}
            Event::Eof if root && depth == 0 => return Ok(()),
            _ => return Err(invalid("Only static SVG geometry is allowed")),
        }
    }
}

fn numbers(value: &str) -> Option<Vec<f32>> {
    let values: Option<Vec<_>> = value
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && v.abs() <= 4096.)
        })
        .collect();
    values.filter(|v| !v.is_empty())
}
