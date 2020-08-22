#include "pch.h"
#include "winrt/gbemu.h"

#include "App.h"
#include "GameBoy.h"
#include "DebuggerViewModel.h"

#include <chrono>
#include <iostream>

using namespace winrt;
using namespace winrt::Windows::UI::Xaml::Controls;
using namespace winrt::Windows::Graphics::Display;
using namespace winrt::Windows::Foundation;
using namespace winrt::Windows::UI::Xaml;
using namespace winrt::Windows::UI::Core;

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

Gameboy::Gameboy(std::shared_ptr<DX::SwapChainRessources> const &scr) : m_scr(scr)
{
    WINRT_ASSERT(m_scr);

    m_emulator.Create();

    com_ptr<IWICImagingFactory> factory;
    check_hresult(CoCreateInstance(CLSID_WICImagingFactory, NULL, CLSCTX_INPROC_SERVER, __uuidof(IWICImagingFactory),
                                   factory.put_void()));

    check_hresult(
        factory->CreateBitmap(144, 160, GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand, m_frame.put()));
}

void Gameboy::SetDisplay(SwapChainPanel const &scp)
{
    std::scoped_lock lock{m_lock};
    m_scp = scp;
    m_scr->SetSwapChainPanel(scp);
}

void Gameboy::SetSize(Size const &size)
{
    std::scoped_lock lock{m_lock};

    m_scr->SetLogicalSize(size);
}

void Gameboy::SetOrientation(DisplayOrientations const orientation)
{
    std::scoped_lock lock{m_lock};
    m_scr->SetOrientation(orientation);
}

void Gameboy::SetDpi(float const dpi)
{
    std::scoped_lock lock{m_lock};
    m_scr->SetDpi(dpi);
}

void Gameboy::SetCompositionScale(float const scaleX, float const scaleY)
{
    std::scoped_lock lock{m_lock};
    m_scr->SetCompositionScale(scaleX, scaleY);
}

void Gameboy::TrimRessources()
{
    std::scoped_lock lock{m_lock};
    m_scr->TrimRessources();
}

void Gameboy::ValidateRessources()
{
    std::scoped_lock lock{m_lock};
    m_scr->ValidateRessources();
}

void Gameboy::RenderFrame()
{
    UpdateFrameCounter();

    std::scoped_lock lock{m_lock};

    // m_emulator.StepFrame();
    UpdateFrameBuffer();

    m_scr->WaitOn();
    DrawFrame();
    m_scr->Present();
}

void Gameboy::UpdateFrameCounter()
{
    m_counter++;
    auto tp = std::chrono::high_resolution_clock::now();
    if (std::chrono::duration_cast<std::chrono::milliseconds>(tp - m_tp).count() >= 1000)
    {
        int fps = m_counter;
        m_counter = 0;
        m_tp = tp;

        m_scp.Dispatcher().RunAsync(CoreDispatcherPriority::Normal, [=]() {
            Application::Current()
                .as<gbemu::implementation::App>()
                ->ViewModel()
                .as<gbemu::implementation::DebuggerViewModel>()
                ->SetFps(fps);
        });
    }
}

void Gameboy::UpdateFrameBuffer()
{
    unsigned char const *gbFrameBuffer = m_emulator.FrameBuffer();

    static WICRect const rc = {0, 0, 144, 160};

    com_ptr<IWICBitmapLock> lock;
    check_hresult(m_frame->Lock(&rc, WICBitmapLockWrite, lock.put()));

    UINT stride = 0;
    check_hresult(lock->GetStride(&stride));

    UINT bufferSize = 0;
    WICInProcPointer dataPtr = nullptr;
    check_hresult(lock->GetDataPointer(&bufferSize, &dataPtr));

    // BGRA
    constexpr UINT GB_COLOR_DARKEST     = 0xFF0F380F;
    constexpr UINT GB_COLOR_DARK        = 0xFF306230;
    constexpr UINT GB_COLOR_LIGHT       = 0xFF8BAC0F;
    constexpr UINT GB_COLOR_LIGHTEST    = 0xFF9BBC0F;
    constexpr UINT GB_COLOR_OFF         = 0xFFCADC9F;

    WINRT_ASSERT(bufferSize == 144 * 160 * sizeof(UINT));

    UINT *pixels = reinterpret_cast<UINT *>(dataPtr);
    UINT pixelCount = bufferSize / sizeof(UINT);
    for (UINT i = 0; i < pixelCount; ++i)
    {
        UINT row = i / 144;
        switch (gbFrameBuffer[i])
        {
        case 1:
            pixels[i] = GB_COLOR_DARKEST;
            break;
        case 2:
            pixels[i] = GB_COLOR_DARK;
            break;
        case 3:
            pixels[i] = GB_COLOR_LIGHT;
            break;
        case 4:
            pixels[i] = GB_COLOR_LIGHTEST;
            break;
        default:
            pixels[i] = GB_COLOR_OFF;
            break;
        }
    }
}

void Gameboy::DrawFrame()
{
    auto const context = m_scr->GetDeviceContext();

    auto const color = D2D1_COLOR_F{1.0f, 0.0f, 0.0f, 1.0f};
    com_ptr<ID2D1SolidColorBrush> brush;
    check_hresult(context->CreateSolidColorBrush(color, brush.put()));

    com_ptr<ID2D1Bitmap1> bitmap;
    check_hresult(context->CreateBitmapFromWicBitmap(m_frame.get(), bitmap.put()));

    auto bitmapSize = bitmap->GetSize();
    auto targetSize = context->GetSize();

    float bitmapRatio = bitmapSize.width / bitmapSize.height;

    float targetToBitmapRatioX = targetSize.width / bitmapSize.width;
    float targetToBitmapRatioY = targetSize.height / bitmapSize.height;

    float bitmapScaling = min(targetToBitmapRatioX, targetToBitmapRatioY);
    bitmapSize.height *= bitmapScaling;
    bitmapSize.width *= bitmapScaling;

    float bitmapOffsetX = (targetSize.width - bitmapSize.width) / 2;
    float bitmapOffsetY = (targetSize.height - bitmapSize.height) / 2;

    D2D1_RECT_F targetRc = {bitmapOffsetX, bitmapOffsetY, bitmapOffsetX + bitmapSize.width,
                            bitmapOffsetY + bitmapSize.height};

    context->BeginDraw();
    context->DrawBitmap(bitmap.get(), targetRc, 1.0f, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR);
    HRESULT hr = context->EndDraw();

    // ignore D2DERR_RECREATE_TARGET, will be handled on Present()
    if (hr != D2DERR_RECREATE_TARGET)
    {
        check_hresult(hr);
    }
}

Emulator &Gameboy::GetEmulator()
{
    return m_emulator;
}

} // namespace gameboy
