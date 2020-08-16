#include "pch.h"
#include "winrt/gbemu.h"

#include "GameBoy.h"

enum Error
{
    OK,
    UNKOWN,
    BAD_PARAM,
};

extern "C"
{
    Error GBEMU_CreateEmulator(void **emulator);
    Error GBEMU_DestroyEmulator(void *emulator);
    Error GBEMU_GetCpuContext(void const *emulator, gameboy::CpuContext *cpuContext);
    Error GBEMU_StepEmulatorFrame(void *emulator);
    Error GBEMU_StepEmulatorInstruction(void *emulator, unsigned char *frameToRender);
    Error GBEMU_GetFrameBuffer(void *emulator, unsigned char const **frameBuffer);
}

namespace gameboy
{

Emulator::Emulator(Emulator &&orig)
{
    m_pimplPtr = orig.m_pimplPtr;
    orig.m_pimplPtr = nullptr;
}

Emulator::~Emulator()
{
    if (m_pimplPtr != nullptr)
    {
        Destroy();
    }
}

void Emulator::Create()
{
    if (m_pimplPtr != nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to create already existing emulator");
    }
    if (Error error = GBEMU_CreateEmulator(&m_pimplPtr))
    {
        throw winrt::hresult_access_denied(L"Failed to create emulator interface");
    }
}

void Emulator::Destroy()
{
    if (m_pimplPtr == nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to destroy non-existing emulator");
    }
    if (Error error = GBEMU_DestroyEmulator(m_pimplPtr))
    {
        throw winrt::hresult_access_denied(L"Failed to destroy emulator");
    }
}

void Emulator::CpuContext(gameboy::CpuContext *pContext) const
{
    if (m_pimplPtr == nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to query cpu context from non-existing emulator");
    }
    if (Error error = GBEMU_GetCpuContext(m_pimplPtr, pContext))
    {
        throw winrt::hresult_access_denied(L"Failed to query cpu context from emulator");
    }
}

bool Emulator::StepInstruction()
{
    unsigned char frameToRender = 0;
    if (m_pimplPtr == nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to step instruction in non-existing emulator");
    }
    if (Error error = GBEMU_StepEmulatorInstruction(m_pimplPtr, &frameToRender))
    {
        throw winrt::hresult_access_denied(L"Failed to step emulator instruction");
    }
    return frameToRender != 0 ? true : false;
}

void Emulator::StepFrame()
{
    if (m_pimplPtr == nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to step instruction in non-existing emulator");
    }
    if (Error error = GBEMU_StepEmulatorFrame(m_pimplPtr))
    {
        throw winrt::hresult_access_denied(L"Failed to step emulator instruction");
    }
}

unsigned char const *Emulator::FrameBuffer() const
{
    const unsigned char *frameBuffer = nullptr;
    if (m_pimplPtr == nullptr)
    {
        throw winrt::hresult_illegal_state_change(L"Attempted to get frame buffer of non-existing emulator");
    }
    if (Error error = GBEMU_GetFrameBuffer(m_pimplPtr, &frameBuffer))
    {
        throw winrt::hresult_access_denied(L"Failed to emulator frame buffer");
    }
    return frameBuffer;
}

} // namespace gameboy
