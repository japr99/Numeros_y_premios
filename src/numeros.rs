//! Lógica de la numeración y los premios (port de Python).
//!
//! Equivalencias con el script original:
//! - `generar_numeracion` ≈ `cargar_numeros_desde_archivo` (parte "else")
//! - `cargar_numeros`     ≈ `cargar_numeros_desde_archivo` (parte "if")
//! - `guardar_numeros`   ≈ `guardar_numeros_en_archivo`
//! - `extraer_premios`   ≈ `extraer_premios`

use rand::seq::SliceRandom;
use std::fs;
use std::io::Write;
use std::path::Path;

/// `str.zfill(len(str(fin)))`: rellena con ceros a la izquierda hasta la
/// anchura del número final. `zfill` de Python no trunca si el número ya es
/// más largo (p.ej. inicio > fin).
fn zfill(num: i64, ancho: usize) -> String {
    let s = num.to_string();
    if s.len() >= ancho {
        s
    } else {
        format!("{}{}", "0".repeat(ancho - s.len()), s)
    }
}

/// Numeración como strings con ceros: `range(inicio, fin+1)` con zfill,
/// igual que la listcomp del original. El orden es ascendente.
pub fn generar_numeracion(inicio: i64, fin: i64) -> Vec<String> {
    let ancho = fin.to_string().len();
    (inicio..=fin).map(|n| zfill(n, ancho)).collect()
}

/// Carga la numeración desde `archivo` (una línea por número). Si el
/// archivo no existe devuelve None (el original lanzaba FileNotFoundError,
/// aquí quien llama comprueba la existencia antes).
pub fn cargar_numeros(archivo: &Path) -> Option<Vec<String>> {
    let content = fs::read_to_string(archivo).ok()?;
    Some(
        content
            .lines()
            .map(|l| l.trim().to_string())
            .collect(),
    )
}

/// `guardar_numeros_en_archivo`: un número por línea (`write(num + "\n")`).
pub fn guardar_numeros(numeros: &[String], archivo: &Path) -> std::io::Result<()> {
    let mut f = fs::File::create(archivo)?;
    for numero in numeros {
        writeln!(f, "{}", numero)?;
    }
    Ok(())
}

/// `extraer_premios`: (premios, numeración sin los premios).
/// - `None` en la cantidad => ([], numeración) — modo "solo crear la
///   lista principal" de la app original.
/// - `Some(c)` con `c > len(numeración)` => (None, numeración intacta):
///   la cantidad excesiva es un error y la numeración NO se modifica
///   (el original dejaba la lista vacía, pero eso destruye los datos del
///   usuario; aquí se preserva y la UI muestra el error sin guardar).
/// - Si la muestra sale vacía (bug heredado del original: su
///   `random.sample(population, 0)` devuelve `[]` y el filtro del mensaje
///   eliminaba TODOS los números), la numeración queda vacía y el mensaje
///   pasa a la rama "lista principal".
pub fn extraer_premios(
    numeros: &[String],
    cantidad: Option<usize>,
) -> (Option<Vec<String>>, Vec<String>) {
    let Some(cantidad) = cantidad else {
        return (Some(vec![]), numeros.to_vec());
    };
    if cantidad > numeros.len() {
        return (None, numeros.to_vec());
    }
    let mut rng = rand::thread_rng();
    let mut premios_extraidos: Vec<String> =
        numeros.choose_multiple(&mut rng, cantidad).cloned().collect();
    // El sort está comentado en el original; los premios salen en orden
    // aleatorio salvo que "Desordenar premios" esté desmarcado (entonces
    // se ordenan explícitamente más abajo).
    let _ = &mut premios_extraidos;
    let numeracion_actualizada: Vec<String> = numeros
        .iter()
        .filter(|num| !premios_extraidos.contains(num))
        .cloned()
        .collect();
    (Some(premios_extraidos), numeracion_actualizada)
}

/// `random.shuffle` (Fisher-Yates del crate rand).
pub fn shuffle(numeros: &mut [String]) {
    let mut rng = rand::thread_rng();
    numeros.shuffle(&mut rng);
}

/// Ramas de mensaje del `generar_premios` original (testeable sin GUI).
///
/// `guardar_premios` persiste los premios y devuelve su Result; el mensaje
/// se construye solo si el guardado tiene éxito (con error, se devuelve el
/// texto de error tal cual lo mostraría la UI).
///
/// - `premios = None` => "No hay suficientes números en la numeración."
///   (cantidad mayor que la numeración; el original devolvía ese texto).
/// - `premios = Some(p)` con `p` no vacío => guarda y "Se han generado
///   N premios, …" (el diálogo solo muestra la cantidad; los premios
///   quedan en el archivo).
/// - `premios = Some(p)` vacío con numeración => "Se ha creado la lista
///   principal …" (cantidad None o muestra vacía por el bug heredado del
///   `random.sample(population, 0)` del original).
/// - `premios = Some(p)` vacío sin numeración => "No se ha generado nada."
pub fn construir_mensaje(
    premios: &Option<Vec<String>>,
    numeracion_vacia: bool,
    desordenar_lista: bool,
    desordenar_premios: bool,
    inicio: i64,
    fin: i64,
    mut guardar_premios: impl FnMut(&[String]) -> Result<(), String>,
) -> Result<String, String> {
    let Some(premios) = premios else {
        return Ok("No hay suficientes números en la numeración.".to_string());
    };
    if premios.is_empty() {
        return Ok(if numeracion_vacia {
            "No se ha generado nada.".to_string()
        } else {
            format!(
                "Se ha creado la lista principal del {} al {}, {}.",
                inicio,
                fin,
                if desordenar_lista { "desordenada" } else { "ordenada" }
            )
        });
    }
    let mut premios = premios.clone();
    if desordenar_premios {
        shuffle(&mut premios);
    } else {
        premios.sort();
    }
    guardar_premios(&premios)?;
    let orden = if desordenar_premios { "desordenados" } else { "ordenados" };
    // El diálogo de la UI es estrecho: solo se muestra la cantidad (los
    // premios quedan guardados en el archivo de premios).
    Ok(format!(
        "Se han generado {} premios, {}.",
        premios.len(),
        orden
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zfill_como_python() {
        assert_eq!(zfill(7, 2), "07");
        assert_eq!(zfill(12, 2), "12");
        // zfill no trunca: más ancho que el fin
        assert_eq!(zfill(123, 2), "123");
    }

    #[test]
    fn generacion_inclusiva_y_ordenada() {
        let nums = generar_numeracion(1, 5);
        assert_eq!(nums, vec!["1", "2", "3", "4", "5"]);
        let nums = generar_numeracion(5, 5);
        assert_eq!(nums, vec!["5"]);
    }

    #[test]
    fn cantidad_ninguna_devuelve_lista_vacia() {
        let nums = generar_numeracion(1, 10);
        let (premios, restante) = extraer_premios(&nums, None);
        assert_eq!(premios, Some(vec![]));
        assert_eq!(restante.len(), 10);
    }

    #[test]
    fn cantidad_excesiva_es_error() {
        let nums = generar_numeracion(1, 3);
        let (premios, restante) = extraer_premios(&nums, Some(10));
        assert!(premios.is_none());
        // La numeración NO se borra: debe quedar intacta para reintentar.
        assert_eq!(restante, nums);
    }

    #[test]
    fn extraccion_sin_repetir() {
        let nums = generar_numeracion(1, 100);
        let (premios, restante) = extraer_premios(&nums, Some(5));
        let premios = premios.unwrap();
        assert_eq!(premios.len(), 5);
        for p in &premios {
            assert!(nums.contains(p));
            assert!(!restante.contains(p));
        }
        assert_eq!(restante.len(), 95);
    }

    #[test]
    fn guardar_y_cargar_roundtrip() {
        let dir = std::env::temp_dir().join("np_test_roundtrip.txt");
        let nums = generar_numeracion(1, 4);
        guardar_numeros(&nums, &dir).unwrap();
        let cargados = cargar_numeros(&dir).unwrap();
        assert_eq!(cargados, nums);
        let _ = fs::remove_file(&dir);
    }

    #[test]
    fn mensaje_premios_generados() {
        let premios = Some(vec!["007".to_string(), "003".to_string()]);
        let mut guardados: Vec<String> = vec![];
        let m = construir_mensaje(
            &premios, false, false, false, 1, 100,
            |p| {
                guardados = p.to_vec();
                Ok(())
            },
        )
        .unwrap();
        // El diálogo ya no incluye la lista de premios, solo la cantidad.
        assert_eq!(m, "Se han generado 2 premios, ordenados.");
        assert_eq!(guardados, vec!["003".to_string(), "007".to_string()]);
    }

    #[test]
    fn mensaje_lista_principal() {
        let m = construir_mensaje(
            &Some(vec![]), false, false, false, 1, 50,
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(m, "Se ha creado la lista principal del 1 al 50, ordenada.");
    }

    #[test]
    fn mensaje_sin_nada() {
        let m = construir_mensaje(
            &Some(vec![]), true, false, false, 1, 50,
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(m, "No se ha generado nada.");
    }

    #[test]
    fn mensaje_cantidad_excesiva() {
        let m = construir_mensaje(
            &None, true, false, false, 1, 50,
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(m, "No hay suficientes números en la numeración.");
    }
}