#pragma once
#include "DebuggerViewModel.g.h"
#include "GameBoy.h"

namespace winrt::gbemu::implementation
{
    struct DebuggerViewModel : DebuggerViewModelT<DebuggerViewModel>
    {
    public:
        DebuggerViewModel();

        Windows::Foundation::Collections::IObservableVector<gbemu::Register> CpuRegisters();

        void UpdateCpuRegisters(const gameboy::Emulator& emulator);

    private:
        void addCpuReg(hstring const &name, hstring const &value);

        Windows::Foundation::Collections::IObservableVector<gbemu::Register> m_cpuRegisters;
    };
}
