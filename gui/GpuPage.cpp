#include "pch.h"
#include "GpuPage.h"
#if __has_include("GpuPage.g.cpp")
#include "GpuPage.g.cpp"
#endif

using namespace winrt;
using namespace Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{

GpuPage::GpuPage()
{
    InitializeComponent();
}

} // namespace winrt::gbemu::implementation
