#pragma once

#include "CpuPage.g.h"

namespace winrt::gbemu::implementation
{

struct CpuPage : CpuPageT<CpuPage>
{
  public:
    CpuPage();

    gbemu::DebuggerViewModel CpuPage::ViewModel();
    void Update();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct CpuPage : CpuPageT<CpuPage, implementation::CpuPage>
{
};

} // namespace winrt::gbemu::factory_implementation
