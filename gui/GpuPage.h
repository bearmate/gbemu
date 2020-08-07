#pragma once

#include "GpuPage.g.h"

namespace winrt::gbemu::implementation
{

struct GpuPage : GpuPageT<GpuPage>
{
    GpuPage();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct GpuPage : GpuPageT<GpuPage, implementation::GpuPage>
{
};

} // namespace winrt::gbemu::factory_implementation
