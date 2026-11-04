//! Resolução determinística do Desafio Diário Global `CAN#DAY`.
//!
//! Mapeia datas do calendário gregoriano (UTC) em quebra-cabeças canônicos
//! de forma uniforme, dispersa e reproduzível mundialmente sem servidor.

/// Erros possíveis na resolução do atalho `CAN#DAY`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanDayError {
    InvalidPrefix,
    InvalidFormat,
    InvalidDate,
    ZeroPuzzles,
}

/// Verifica se o ano é bissexto no calendário gregoriano.
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Retorna a quantidade de dias de um determinado mês.
pub const fn days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => {
            if is_leap_year(year) {
                Some(29)
            } else {
                Some(28)
            }
        }
        _ => None,
    }
}

/// Valida uma data (ano, mês, dia).
pub const fn is_valid_date(year: i32, month: u32, day: u32) -> bool {
    if let Some(max_days) = days_in_month(year, month) {
        day >= 1 && day <= max_days
    } else {
        false
    }
}

/// Converte (ano, mês, dia) em dias transcorridos desde 1970-01-01 (Época Unix).
///
/// Algoritmo civil gregoriano puramente aritmético sem alocação ou dependências.
pub const fn days_since_epoch(year: i32, month: u32, day: u32) -> i64 {
    let y = year - (month <= 2) as i32;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u32;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe as i32 - 719468) as i64
}

/// Mapeia deterministicamente uma data em um ID de quebra-cabeça CAN (1..=total_puzzles).
pub fn can_day_id_from_date(year: i32, month: u32, day: u32, total_puzzles: usize) -> usize {
    if total_puzzles == 0 {
        return 0;
    }
    let days = days_since_epoch(year, month, day);

    // Embaralhamento determinístico estilo SplitMix64 para dispersão diária
    let mut h = (days as u64).wrapping_add(0x9e3779b97f4a7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^= h >> 31;

    (h as usize % total_puzzles) + 1
}

/// Resolve o identificador `CAN#DAY` ou `CAN#DAY:YYYY-MM-DD` para o ID do quebra-cabeça.
pub fn resolve_can_day(input: &str, total_puzzles: usize) -> Result<usize, CanDayError> {
    if total_puzzles == 0 {
        return Err(CanDayError::ZeroPuzzles);
    }

    if !input.starts_with("CAN#DAY") {
        return Err(CanDayError::InvalidPrefix);
    }

    if input == "CAN#DAY" {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| CanDayError::InvalidDate)?
            .as_secs();
        let days = (now / 86400) as i64;
        let mut h = (days as u64).wrapping_add(0x9e3779b97f4a7c15);
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
        h ^= h >> 31;
        return Ok((h as usize % total_puzzles) + 1);
    }

    let date_str = input
        .strip_prefix("CAN#DAY:")
        .ok_or(CanDayError::InvalidFormat)?;

    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() != 3 {
        return Err(CanDayError::InvalidFormat);
    }

    let year: i32 = parts[0].parse().map_err(|_| CanDayError::InvalidFormat)?;
    let month: u32 = parts[1].parse().map_err(|_| CanDayError::InvalidFormat)?;
    let day: u32 = parts[2].parse().map_err(|_| CanDayError::InvalidFormat)?;

    if !is_valid_date(year, month, day) {
        return Err(CanDayError::InvalidDate);
    }

    Ok(can_day_id_from_date(year, month, day, total_puzzles))
}
