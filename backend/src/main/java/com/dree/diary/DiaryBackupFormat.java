package com.dree.diary;

import java.time.Instant;
import java.time.LocalDate;
import java.time.format.DateTimeParseException;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

public final class DiaryBackupFormat {
    static final int VERSION = 1;

    private DiaryBackupFormat() {
    }

    public record Entry(String date, String body, String createdAt, String updatedAt) {
    }

    public record Backup(int version, List<Entry> entries) {
    }

    static List<Entry> read(Object document) {
        if (!(document instanceof Map<?, ?> root)
                || !Integer.valueOf(VERSION).equals(root.get("version"))
                || !(root.get("entries") instanceof List<?> records)) {
            throw new IllegalArgumentException("备份格式或版本不受支持");
        }

        List<Entry> result = new ArrayList<>(records.size());
        Set<String> dates = new HashSet<>();
        for (Object row : records) {
            if (!(row instanceof Map<?, ?> fields)) {
                throw new IllegalArgumentException("存在无效的日记记录");
            }

            String date = stringField(fields, "date");
            String body = stringField(fields, "body");
            String createdAt = stringField(fields, "createdAt");
            String updatedAt = stringField(fields, "updatedAt");
            try {
                if (!LocalDate.parse(date).toString().equals(date)) {
                    throw new IllegalArgumentException("日记日期格式不正确");
                }
                Instant.parse(createdAt);
                Instant.parse(updatedAt);
            } catch (DateTimeParseException exception) {
                throw new IllegalArgumentException("日记日期或时间格式不正确", exception);
            }

            if (body.isBlank()) {
                throw new IllegalArgumentException("备份含空正文");
            }
            if (!dates.add(date)) {
                throw new IllegalArgumentException("备份含重复日记日期");
            }
            result.add(new Entry(date, body, createdAt, updatedAt));
        }
        return result;
    }

    private static String stringField(Map<?, ?> fields, String name) {
        if (fields.get(name) instanceof String value) {
            return value;
        }
        throw new IllegalArgumentException("日记字段缺失或类型不正确");
    }
}
