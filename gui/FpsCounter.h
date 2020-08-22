#pragma once
#include "FpsCounter.g.h"

#include <atomic>

namespace winrt::gbemu::implementation
{
    struct FpsCounter : FpsCounterT<FpsCounter>
    {
      public:
        FpsCounter() = default;

        int Value();
        void Value(int value);

        winrt::event_token PropertyChanged(Windows::UI::Xaml::Data::PropertyChangedEventHandler const& handler);
        void PropertyChanged(winrt::event_token const& token) noexcept;

      private:
        int m_value{0};

        event<Windows::UI::Xaml::Data::PropertyChangedEventHandler> m_propertyChanged;
    };
}
