package com.dree.diary;

import java.time.LocalDate;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class DemoEntryController {

    @GetMapping("/api/demo-entry")
    public DemoEntry getDemoEntry() {
        return new DemoEntry(LocalDate.now().toString(), "这条测试日记来自 Spring Boot。");
    }

    public record DemoEntry(String date, String body) {
    }
}