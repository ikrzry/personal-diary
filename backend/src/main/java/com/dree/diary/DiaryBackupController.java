package com.dree.diary;

import java.util.List;

import org.springframework.http.HttpStatus;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.transaction.annotation.Transactional;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.server.ResponseStatusException;

@RestController
@RequestMapping("/api/backup")
public class DiaryBackupController {
    private final JdbcTemplate jdbc;

    public DiaryBackupController(JdbcTemplate jdbc) {
        this.jdbc = jdbc;
    }

    @GetMapping
    public DiaryBackupFormat.Backup export() {
        var entries = jdbc.query("""
            SELECT entry_date, body, created_at, updated_at
            FROM diary_entry
            ORDER BY entry_date
            """, (row, index) -> new DiaryBackupFormat.Entry(
                row.getString("entry_date"), row.getString("body"),
                row.getString("created_at"), row.getString("updated_at")
            ));
        return new DiaryBackupFormat.Backup(DiaryBackupFormat.VERSION, entries);
    }

    @PostMapping("/restore")
    @Transactional
    public RestoreResult restore(@RequestBody Object document) {
        List<DiaryBackupFormat.Entry> entries;
        try {
            entries = DiaryBackupFormat.read(document);
        } catch (IllegalArgumentException exception) {
            throw new ResponseStatusException(HttpStatus.BAD_REQUEST, exception.getMessage());
        }

        Long count = jdbc.queryForObject("SELECT COUNT(*) FROM diary_entry", Long.class);
        if (count == null || count != 0) {
            throw new ResponseStatusException(HttpStatus.CONFLICT, "目标日记库已有记录");
        }

        for (DiaryBackupFormat.Entry entry : entries) {
            jdbc.update("""
                INSERT INTO diary_entry (entry_date, body, created_at, updated_at)
                VALUES (?, ?, ?, ?)
                """, entry.date(), entry.body(), entry.createdAt(), entry.updatedAt());
        }
        return new RestoreResult(entries.size());
    }

    public record RestoreResult(int imported) {
    }
}
