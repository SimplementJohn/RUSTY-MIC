//! Downloads the newest release from GitHub, checks its signature and says how it went. With the path of a program,
//! puts the release in its place, as an update does. Else nothing is installed.

fn main() -> Result<(), updater::Error> {
    let Some(release) = updater::check("0.0.1")? else {
        println!("no release");
        return Ok(());
    };
    let steps = std::cell::Cell::new(0);
    let last = std::cell::Cell::new((0, None));
    let program = updater::download(&release, &|received, total| {
        steps.set(steps.get() + 1);
        last.set((received, total));
    })?;
    println!(
        "{}: {} bytes, {} steps, last {:?}",
        release.version,
        program.len(),
        steps.get(),
        last.get()
    );
    if let Some(path) = std::env::args().nth(1) {
        updater::install(&updater::Paths::beside(path.as_ref()), &program)?;
        println!("in place: {path}");
    }
    Ok(())
}
