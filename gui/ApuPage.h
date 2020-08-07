#pragma once

#include "ApuPage.g.h"

namespace winrt::gbemu::implementation
{

struct ApuPage : ApuPageT<ApuPage>
{
    ApuPage();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct ApuPage : ApuPageT<ApuPage, implementation::ApuPage>
{
};

} // namespace winrt::gbemu::factory_implementation
