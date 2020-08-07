#include "pch.h"
#include "DebuggerViewModel.h"
#include "DebuggerViewModel.g.cpp"

#include "Register.h"

namespace winrt::gbemu::implementation
{
    DebuggerViewModel::DebuggerViewModel() {
        m_cpuRegisters = winrt::single_threaded_observable_vector<gbemu::Register>();

        addCpuReg(L"a", L"0x0000");
        addCpuReg(L"b", L"0x0001");
        addCpuReg(L"c", L"0x0002");
        addCpuReg(L"d", L"0x0003");
        addCpuReg(L"e", L"0x0004");
        addCpuReg(L"f", L"0x0005");
        addCpuReg(L"h", L"0x0006");
        addCpuReg(L"l", L"0x0007");
    }

    Windows::Foundation::Collections::IObservableVector<gbemu::Register> DebuggerViewModel::CpuRegisters()
    {
        return m_cpuRegisters;
    }

    void DebuggerViewModel::addCpuReg(hstring const& name, hstring const& value)
    {
        m_cpuRegisters.Append(winrt::make<gbemu::implementation::Register>(name, value));
    }
}
