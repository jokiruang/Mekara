#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Latihan,
    Simulasi,
    Subtes,
}

impl Mode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "latihan" => Some(Self::Latihan),
            "simulasi" => Some(Self::Simulasi),
            "subtes" => Some(Self::Subtes),
            _ => None,
        }
    }

    /// Di latihan siswa memilih sendiri urutan subtes, jadi tidak ada yang mulai otomatis.
    pub fn starts_automatically(&self) -> bool {
        *self != Self::Latihan
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionStatus {
    Waiting,
    Active,
    Done,
}

impl SectionStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "waiting" => Some(Self::Waiting),
            "active" => Some(Self::Active),
            "done" => Some(Self::Done),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Active => "active",
            Self::Done => "done",
        }
    }
}

/// Waktu dalam detik unix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedSection {
    pub section_id: u64,
    pub duration_secs: i64,
    pub status: SectionStatus,
    pub starts_at: Option<i64>,
    pub deadline_at: Option<i64>,
    pub finished_at: Option<i64>,
}

/// Jadwal satu percobaan. Semua keputusan waktu ujian ada di sini, bukan di browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    pub mode: Mode,
    pub transition_secs: i64,
    pub sections: Vec<TimedSection>,
}

impl Timeline {
    pub fn active(&self) -> Option<&TimedSection> {
        self.sections.iter().find(|s| s.status == SectionStatus::Active)
    }

    pub fn is_complete(&self) -> bool {
        self.sections.iter().all(|s| s.status == SectionStatus::Done)
    }

    fn activate(section: &mut TimedSection, at: i64) {
        section.status = SectionStatus::Active;
        section.starts_at = Some(at);
        section.deadline_at = Some(at + section.duration_secs);
    }

    pub fn begin(&mut self, now: i64) {
        if self.mode.starts_automatically()
            && let Some(first) = self.sections.first_mut()
        {
            Self::activate(first, now);
        }
    }

    /// Mulai satu subtes pilihan siswa. Hanya untuk latihan.
    pub fn open(&mut self, section_id: u64, now: i64) -> bool {
        if self.mode != Mode::Latihan || self.active().is_some() {
            return false;
        }
        let waiting = |s: &&mut TimedSection| s.section_id == section_id && s.status == SectionStatus::Waiting;
        match self.sections.iter_mut().find(waiting) {
            Some(section) => {
                Self::activate(section, now);
                true
            }
            None => false,
        }
    }

    /// Tutup subtes aktif pada `at`, lalu jadwalkan berikutnya setelah jeda.
    fn close_active(&mut self, at: i64) {
        let Some(index) = self.sections.iter().position(|s| s.status == SectionStatus::Active) else {
            return;
        };
        self.sections[index].status = SectionStatus::Done;
        self.sections[index].finished_at = Some(at);
        if self.mode.starts_automatically() {
            let next = self.sections.iter_mut().find(|s| s.status == SectionStatus::Waiting);
            if let Some(next) = next {
                Self::activate(next, at + self.transition_secs);
            }
        }
    }

    /// Siswa menyelesaikan subtes lebih awal. Tidak berlaku selama jeda.
    pub fn finish_active(&mut self, now: i64) -> bool {
        let started = self.active().is_some_and(|s| s.starts_at.is_some_and(|at| at <= now));
        if started {
            self.close_active(now);
        }
        started
    }

    /// Kejar waktu yang sudah lewat, misalnya saat siswa menutup browser. Mengembalikan apakah ada perubahan.
    pub fn catch_up(&mut self, now: i64, grace: i64) -> bool {
        let mut changed = false;
        while let Some(deadline) = self.active().and_then(|s| s.deadline_at) {
            if now <= deadline + grace {
                break;
            }
            self.close_active(deadline);
            changed = true;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeline(mode: Mode) -> Timeline {
        let section = |section_id| TimedSection {
            section_id,
            duration_secs: 60,
            status: SectionStatus::Waiting,
            starts_at: None,
            deadline_at: None,
            finished_at: None,
        };
        Timeline {
            mode,
            transition_secs: 10,
            sections: vec![section(1), section(2), section(3)],
        }
    }

    #[test]
    fn simulasi_pindah_otomatis_setelah_jeda() {
        let mut t = timeline(Mode::Simulasi);
        t.begin(1000);
        assert!(!t.catch_up(1063, 3));
        assert!(t.catch_up(1064, 3));
        let active = t.active().unwrap();
        assert_eq!(
            (active.section_id, active.starts_at, active.deadline_at),
            (2, Some(1070), Some(1130))
        );
    }

    #[test]
    fn browser_ditutup_lama_semua_subtes_selesai() {
        let mut t = timeline(Mode::Simulasi);
        t.begin(1000);
        assert!(t.catch_up(9999, 3));
        assert!(t.is_complete());
        assert_eq!(t.sections[2].finished_at, Some(1200));
    }

    #[test]
    fn simulasi_tidak_bisa_memilih_subtes() {
        let mut t = timeline(Mode::Simulasi);
        t.begin(0);
        assert!(!t.open(3, 0));
    }

    #[test]
    fn latihan_satu_subtes_aktif_dan_tidak_lanjut_sendiri() {
        let mut t = timeline(Mode::Latihan);
        t.begin(0);
        assert!(t.active().is_none());
        assert!(t.open(2, 0));
        assert!(!t.open(1, 5));
        assert!(t.finish_active(10));
        assert!(t.active().is_none());
        assert!(!t.open(2, 11));
        assert!(t.open(1, 11));
    }

    #[test]
    fn jeda_tidak_bisa_dilewati_dengan_selesai() {
        let mut t = timeline(Mode::Simulasi);
        t.begin(0);
        assert!(t.finish_active(5));
        assert!(!t.finish_active(6));
        assert!(t.finish_active(15));
    }
}
