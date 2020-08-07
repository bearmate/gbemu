#include "pch.h"
#include "ApuPage.h"
#if __has_include("ApuPage.g.cpp")
#include "ApuPage.g.cpp"
#endif

using namespace winrt;
using namespace Windows::UI::Xaml;

namespace winrt::gbemu::implementation
{

ApuPage::ApuPage()
{
    InitializeComponent();
}

} // namespace winrt::gbemu::implementation
