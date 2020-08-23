#include "pch.h"
#include "DebuggerViewModel.h"
#include "DebuggerViewModel.g.cpp"

#include "Register.h"

#include <sstream>
#include <iomanip>

namespace winrt::gbemu::implementation
{

DebuggerViewModel::DebuggerViewModel()
{
    m_fps = winrt::make<gbemu::implementation::FpsCounter>();
    m_cpuRegisters = winrt::single_threaded_observable_vector<gbemu::Register>();

    addCpuReg(L"a", L"0x00");
    addCpuReg(L"b", L"0x00");
    addCpuReg(L"d", L"0x00");
    addCpuReg(L"h", L"0x00");
    addCpuReg(L"pc", L"0x0000");
    addCpuReg(L"f", L"0x00");
    addCpuReg(L"c", L"0x00");
    addCpuReg(L"e", L"0x00");
    addCpuReg(L"l", L"0x00");
    addCpuReg(L"sp", L"0x0000");
}

void DebuggerViewModel::UpdateCpuRegisters(const gameboy::Emulator& emulator)
{
    gameboy::CpuContext cpuContext;
    ZeroMemory(&cpuContext, sizeof(cpuContext));
    emulator.CpuContext(&cpuContext);

    auto registerToString = [](auto reg) {
        std::wstringstream stream;
        stream << L"0x" << std::setfill(L'0') << std::setw(sizeof(reg) * 2) << std::hex << reg;
        return stream.str();
    };

    m_cpuRegisters.GetAt(0).Value(registerToString(cpuContext.a));
    m_cpuRegisters.GetAt(1).Value(registerToString(cpuContext.b));
    m_cpuRegisters.GetAt(2).Value(registerToString(cpuContext.d));
    m_cpuRegisters.GetAt(3).Value(registerToString(cpuContext.h));
    m_cpuRegisters.GetAt(4).Value(registerToString(cpuContext.pc));
    m_cpuRegisters.GetAt(5).Value(registerToString(cpuContext.f));
    m_cpuRegisters.GetAt(6).Value(registerToString(cpuContext.c));
    m_cpuRegisters.GetAt(7).Value(registerToString(cpuContext.e));
    m_cpuRegisters.GetAt(8).Value(registerToString(cpuContext.l));
    m_cpuRegisters.GetAt(9).Value(registerToString(cpuContext.sp));
}

void DebuggerViewModel::UpdateCpuRegisters()
{
    m_cpuRegisters.GetAt(0).Value(L"??");
    m_cpuRegisters.GetAt(1).Value(L"??");
    m_cpuRegisters.GetAt(2).Value(L"??");
    m_cpuRegisters.GetAt(3).Value(L"??");
    m_cpuRegisters.GetAt(4).Value(L"????");
    m_cpuRegisters.GetAt(5).Value(L"??");
    m_cpuRegisters.GetAt(6).Value(L"??");
    m_cpuRegisters.GetAt(7).Value(L"??");
    m_cpuRegisters.GetAt(8).Value(L"??");
    m_cpuRegisters.GetAt(9).Value(L"????");
}

void DebuggerViewModel::UpdateDisassembly(gameboy::Emulator const &emulator)
{
    m_disassembly = emulator.QueryDisassembly();
}

void DebuggerViewModel::UpdateDisassembly()
{
    m_disassembly = L"[not available]";
}

hstring DebuggerViewModel::Disassembly()
{
    return m_disassembly;
}

Windows::Foundation::Collections::IObservableVector<gbemu::Register> DebuggerViewModel::CpuRegisters()
{
    return m_cpuRegisters;
}

gbemu::FpsCounter DebuggerViewModel::Fps()
{
    return m_fps;
}

void DebuggerViewModel::addCpuReg(hstring const &name, hstring const &value)
{
    m_cpuRegisters.Append(winrt::make<gbemu::implementation::Register>(name, value));
}

void DebuggerViewModel::SetFps(int const fps)
{
    m_fps.Value(fps);
}

} // namespace winrt::gbemu::implementation

