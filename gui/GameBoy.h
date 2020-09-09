#pragma once

#include "Display.h"

#include <wincodec.h>

#include <chrono>
#include <cstdint>
#include <mutex>

namespace gameboy
{

struct CpuContext
{
    uint8_t a;
    uint8_t b;
    uint8_t c;
    uint8_t d;
    uint8_t e;
    uint8_t f;
    uint8_t h;
    uint8_t l;
    uint16_t pc;
    uint16_t sp;
};

struct Emulator
{
  public:
    Emulator() = default;
    Emulator(const Emulator &) = delete;
    Emulator(Emulator &&orig);
    ~Emulator();

    void Create();
    void Destroy();

    bool StepInstruction();
    void StepFrame();

    unsigned char const *FrameBuffer() const;
    void CpuContext(CpuContext *pContext) const;

    winrt::hstring QueryDisassembly() const;

  private:
    mutable void *m_pimplPtr{nullptr};
};

struct Gameboy
{
  public:
    Gameboy(std::shared_ptr<DX::SwapChainRessources> const &scr);

    void SetDisplay(winrt::Windows::UI::Xaml::Controls::SwapChainPanel const &scp);

    void SetSize(winrt::Windows::Foundation::Size const &size);
    void SetOrientation(winrt::Windows::Graphics::Display::DisplayOrientations const orientation);
    void SetDpi(float const dpi);
    void SetCompositionScale(float const scaleX, float const scaleY);

    void TogglePaused();
    void Step();

    void TrimRessources();
    void ValidateRessources();

    void RenderFrame();

    Emulator &GetEmulator();

    bool IsPaused() const;

  private:
    void UpdateFrameCounter();
    void UpdateFrameBuffer();
    void DrawFrame();

    using Clock = std::chrono::system_clock;
    using TimePoint = std::chrono::time_point<Clock>;

    std::atomic_bool m_paused{true};

    TimePoint m_tp{Clock::now()};
    TimePoint m_counter_tp{Clock::now()};
    int m_counter{0};

    winrt::Windows::UI::Xaml::Controls::SwapChainPanel m_scp{nullptr};

    winrt::com_ptr<IWICBitmap> m_frame;

    std::shared_ptr<DX::SwapChainRessources> m_scr;
    std::mutex m_lock;

    Emulator m_emulator;
};

} // namespace gameboy
