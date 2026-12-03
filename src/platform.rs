//! Partes que mudam entre Android e desktop: onde salvar os dados e como
//! copiar texto para a área de transferência.

use std::path::PathBuf;
use std::sync::OnceLock;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<winit::platform::android::activity::AndroidApp> = OnceLock::new();

#[cfg(target_os = "android")]
pub fn init_android(app: &winit::platform::android::activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        let _ = DATA_DIR.set(dir);
    }
    let _ = ANDROID_APP.set(app.clone());
}

fn data_dir() -> PathBuf {
    if let Some(dir) = DATA_DIR.get() {
        return dir.clone();
    }
    #[cfg(not(target_os = "android"))]
    {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(".number-checker");
        }
    }
    PathBuf::from(".")
}

fn state_file() -> PathBuf {
    data_dir().join("number_checker_state.txt")
}

pub fn load_state() -> Option<String> {
    std::fs::read_to_string(state_file()).ok()
}

pub fn save_state(text: &str) {
    let path = state_file();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Grava num arquivo temporário e renomeia, para não corromper o arquivo
    // se o app for fechado no meio da gravação.
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// Copia o texto para a área de transferência. Retorna `true` se deu certo.
pub fn copy_to_clipboard(ctx: &eframe::egui::Context, text: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        let _ = ctx;
        match android_copy(text) {
            Ok(()) => true,
            Err(e) => {
                log::error!("Falha ao copiar: {e}");
                false
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        ctx.copy_text(text.to_owned());
        true
    }
}

#[cfg(target_os = "android")]
fn android_copy(text: &str) -> Result<(), String> {
    use jni::objects::JObject;

    let app = ANDROID_APP.get().ok_or("app não inicializado")?;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }
        .map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };

    let result = (|| -> jni::errors::Result<()> {
        // Em versões antigas do Android o ClipboardManager precisa de um Looper
        // na thread atual.
        let looper = env
            .call_static_method(
                "android/os/Looper",
                "myLooper",
                "()Landroid/os/Looper;",
                &[],
            )?
            .l()?;
        if looper.is_null() {
            env.call_static_method("android/os/Looper", "prepare", "()V", &[])?;
        }

        let service_name = env.new_string("clipboard")?;
        let clipboard = env
            .call_method(
                &activity,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[(&service_name).into()],
            )?
            .l()?;

        let label = env.new_string("Number Checker")?;
        let content = env.new_string(text)?;
        let clip = env
            .call_static_method(
                "android/content/ClipData",
                "newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[(&label).into(), (&content).into()],
            )?
            .l()?;

        env.call_method(
            &clipboard,
            "setPrimaryClip",
            "(Landroid/content/ClipData;)V",
            &[(&clip).into()],
        )?;
        Ok(())
    })();

    if result.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result.map_err(|e| e.to_string())
}
