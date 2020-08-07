#include "pch.h"
#include "MemPage.h"
#if __has_include("MemPage.g.cpp")
#include "MemPage.g.cpp"
#endif

using namespace winrt;
using namespace Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{

MemPage::MemPage()
{
    InitializeComponent();
}

} // namespace winrt::gbemu::implementation
