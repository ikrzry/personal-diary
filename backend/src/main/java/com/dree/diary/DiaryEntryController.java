package com.dree.diary;

import java.time.Instant;
import java.time.LocalDate;

import org.springframework.format.annotation.DateTimeFormat;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.web.bind.annotation.*;
import org.springframework.web.server.ResponseStatusException;

@RestController
@RequestMapping("/api/entries")
public class DiaryEntryController {

    private final JdbcTemplate jdbc;

    public DiaryEntryController(JdbcTemplate jdbc) {
        this.jdbc = jdbc;
    }

    @GetMapping("/{date}")
    public ResponseEntity<DiaryEntry> read(
            @PathVariable("date") @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate date) {
        var entries = jdbc.query(
                "SELECT entry_date, body FROM diary_entry WHERE entry_date = ?",
                (row, index) -> new DiaryEntry(row.getString("entry_date"), row.getString("body")),
                date.toString()
        );

        if (entries.isEmpty()) {
            return ResponseEntity.notFound().build();
        }
        return ResponseEntity.ok(entries.getFirst());
    }

    @PutMapping("/{date}")
    @ResponseStatus(HttpStatus.NO_CONTENT)
    public void save(
            @PathVariable("date") @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate date,
            @RequestBody SaveEntry request) {
        if (request.body() == null || request.body().isBlank()) {
            throw new ResponseStatusException(HttpStatus.BAD_REQUEST, "日记正文不能为空");
        }

        String now = Instant.now().toString();
        jdbc.update("""
            INSERT INTO diary_entry (entry_date, body, created_at, updated_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(entry_date) DO UPDATE SET
                body = excluded.body,
                updated_at = excluded.updated_at
            """, date.toString(), request.body(), now, now);
    }

    public record DiaryEntry(String date, String body) {}
    public record SaveEntry(String body) {}
}