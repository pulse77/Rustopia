// SPDX-License-Identifier: MIT
// Self-tests report every failed check instead of stopping at the first one.
#pragma once
#include <exception>
#include <iostream>
#include <string>
inline int failed_checks=0;
inline void test_failed(const std::string& what) { ++failed_checks; std::cout<<"FAIL: "<<what<<std::endl; }
template<class Test> void run_test(const char* name,Test test) {
    const int before=failed_checks;
    try { test(); } catch(const std::exception& e) { test_failed(std::string(name)+" stopped: "+e.what()); }
    if(failed_checks!=before) std::cout<<name<<": "<<failed_checks-before<<" failed"<<std::endl;
}
