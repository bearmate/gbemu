#pragma once

#include "MemPage.g.h"

namespace winrt::gbemu::implementation
{

struct MemPage : MemPageT<MemPage>
{
    MemPage();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct MemPage : MemPageT<MemPage, implementation::MemPage>
{
};

} // namespace winrt::gbemu::factory_implementation
