package com.dree.diary;

import org.springframework.boot.context.event.ApplicationReadyEvent;
import org.springframework.context.event.EventListener;
import org.springframework.stereotype.Component;

@Component
public class BackendReadyReporter {

    @EventListener
    public void reportPort(ApplicationReadyEvent event) {
        Integer port = event.getApplicationContext()
                .getEnvironment()
                .getProperty("local.server.port", Integer.class);

        if (port != null) {
            System.out.println("DIARY_READY_PORT=" + port);
        }
    }
}