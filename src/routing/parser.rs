pub fn extract_matches(routes: Vec<String>, target: &str, index: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for route in routes {
        let parts: Vec<&str> = route.split('/').collect();
        if let Some(curr) = parts.get(index)
            && (*curr == target || is_param(curr))
        {
            out.push(route.to_string())
        }
    }
    out
}

pub fn extract_params(user_route: &str, target_route: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let target_parts: Vec<&str> = target_route.split('/').collect();
    let user_parts = user_route.split('/');
    for (i, user_part) in user_parts.enumerate() {
        if let Some(curr) = target_parts.get(i)
            && is_param(curr)
        {
            out.push(user_part.to_string())
        }
    }
    out
}

fn is_param(curr: &str) -> bool {
    curr.starts_with('{') && curr.ends_with('}')
}
