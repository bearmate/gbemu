#pragma once

#include "CartridgePage.g.h"

namespace winrt::gbemu::implementation
{

struct CartridgePage : CartridgePageT<CartridgePage>
{
    CartridgePage();
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct CartridgePage : CartridgePageT<CartridgePage, implementation::CartridgePage>
{
};

} // namespace winrt::gbemu::factory_implementation
