#pragma once

#include <cstdint>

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

  private:
    void *m_pimplPtr{nullptr};
};

} // namespace gameboy
