// A saída de som no Windows: waveOut (winmm), com quatro pedacinhos de
// ~23 ms na fila. Um fio só para o som pede amostras ao mixer.

use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

const PEDACO: usize = 1024;
const FILA: usize = 4;

pub fn som_inicia() {
    let _ = std::thread::Builder::new()
        .name("som".into())
        .spawn(|| unsafe {
            let ev = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
            if ev.is_null() {
                return;
            }
            let taxa = crate::som::TAXA;
            let fmt = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: 1,
                nSamplesPerSec: taxa,
                nAvgBytesPerSec: taxa * 2,
                nBlockAlign: 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut hwo: HWAVEOUT = std::ptr::null_mut();
            if waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, ev as usize, 0, CALLBACK_EVENT) != 0 {
                return;
            }
            let mut dados: Vec<Vec<i16>> = (0..FILA).map(|_| vec![0i16; PEDACO]).collect();
            let mut cab: Vec<WAVEHDR> = dados
                .iter_mut()
                .map(|d| WAVEHDR {
                    lpData: d.as_mut_ptr() as *mut u8,
                    dwBufferLength: (PEDACO * 2) as u32,
                    dwBytesRecorded: 0,
                    dwUser: 0,
                    dwFlags: 0,
                    dwLoops: 0,
                    lpNext: std::ptr::null_mut(),
                    reserved: 0,
                })
                .collect();
            let tam = std::mem::size_of::<WAVEHDR>() as u32;
            let mut buf = Vec::new();
            for (h, d) in cab.iter_mut().zip(dados.iter_mut()) {
                waveOutPrepareHeader(hwo, h, tam);
                crate::tocador::preenche(d, &mut buf);
                waveOutWrite(hwo, h, tam);
            }
            loop {
                WaitForSingleObject(ev, 50);
                for (h, d) in cab.iter_mut().zip(dados.iter_mut()) {
                    let flags = std::ptr::addr_of!(h.dwFlags).read_unaligned();
                    if flags & WHDR_DONE != 0 {
                        crate::tocador::preenche(d, &mut buf);
                        std::ptr::addr_of_mut!(h.dwFlags).write_unaligned(flags & !WHDR_DONE);
                        waveOutWrite(hwo, h, tam);
                    }
                }
            }
        });
}
