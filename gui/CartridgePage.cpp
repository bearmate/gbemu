#include "pch.h"
#include "CartridgePage.h"
#if __has_include("CartridgePage.g.cpp")
#include "CartridgePage.g.cpp"
#endif

using namespace winrt;
using namespace Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{

CartridgePage::CartridgePage()
{
    InitializeComponent();
}

} // namespace winrt::gbemu::implementation
