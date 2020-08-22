#include "pch.h"
#include "FpsCounter.h"
#include "FpsCounter.g.cpp"

namespace winrt::gbemu::implementation
{
    int FpsCounter::Value()
    {
        return m_value;
    }

    void FpsCounter::Value(int value)
    {
        if (m_value != value)
        {
            m_value = value;
            m_propertyChanged(*this, Windows::UI::Xaml::Data::PropertyChangedEventArgs{L"Value"});
        }
    }

    winrt::event_token FpsCounter::PropertyChanged(Windows::UI::Xaml::Data::PropertyChangedEventHandler const& handler)
    {
        return m_propertyChanged.add(handler);
    }

    void FpsCounter::PropertyChanged(winrt::event_token const& token) noexcept
    {
        m_propertyChanged.remove(token);
    }
}
