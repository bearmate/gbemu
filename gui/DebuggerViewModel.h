#pragma once
#include "DebuggerViewModel.g.h"
#include "GameBoy.h"
#include "FpsCounter.h"

namespace winrt::gbemu::implementation
{
    struct DebuggerViewModel : DebuggerViewModelT<DebuggerViewModel>
    {
    public:
        DebuggerViewModel();

        gbemu::FpsCounter Fps();
        Windows::Foundation::Collections::IObservableVector<gbemu::Register> CpuRegisters();
        hstring Disassembly();

        void UpdateDisassembly(const gameboy::Emulator &emulator);
        void UpdateDisassembly();
        void UpdateCpuRegisters(const gameboy::Emulator& emulator);
        void UpdateCpuRegisters();
        void SetFps(int fps);

    private:
        void addCpuReg(hstring const &name, hstring const &value);

        Windows::Foundation::Collections::IObservableVector<gbemu::Register> m_cpuRegisters;
        gbemu::FpsCounter m_fps{nullptr};
        hstring m_disassembly{L""};
    };
}
