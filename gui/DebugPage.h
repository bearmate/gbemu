#pragma once

#include "DebugPage.g.h"

namespace winrt::gbemu::implementation
{

struct DebugPage : DebugPageT<DebugPage>
{
  public:
    DebugPage();

    gbemu::DebuggerViewModel ViewModel();

    void DebugNavigation_SelectionChanged(
        winrt::Microsoft::UI::Xaml::Controls::NavigationView const &sender,
        winrt::Microsoft::UI::Xaml::Controls::NavigationViewSelectionChangedEventArgs const &args);

  private:
    gbemu::DebuggerViewModel m_ViewModel{nullptr};
};

} // namespace winrt::gbemu::implementation

namespace winrt::gbemu::factory_implementation
{

struct DebugPage : DebugPageT<DebugPage, implementation::DebugPage>
{
};

} // namespace winrt::gbemu::factory_implementation
