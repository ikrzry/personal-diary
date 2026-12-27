package com.dree.diary;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

import jakarta.servlet.FilterChain;
import jakarta.servlet.ServletException;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;

import org.springframework.stereotype.Component;
import org.springframework.web.filter.OncePerRequestFilter;

@Component
public class DesktopAccessFilter extends OncePerRequestFilter {
    private final byte[] expectedAuthorization = expectedAuthorization();

    @Override
    protected void doFilterInternal(
            HttpServletRequest request,
            HttpServletResponse response,
            FilterChain chain) throws ServletException, IOException {
        String provided = request.getHeader("Authorization");
        if (expectedAuthorization == null || provided == null
                || !MessageDigest.isEqual(
                    expectedAuthorization, provided.getBytes(StandardCharsets.UTF_8))) {
            response.setHeader("WWW-Authenticate", "Bearer");
            response.setStatus(HttpServletResponse.SC_UNAUTHORIZED);
            return;
        }

        chain.doFilter(request, response);
    }

    private static byte[] expectedAuthorization() {
        String token = System.getenv("DIARY_SESSION_TOKEN");
        if (token == null || token.isBlank()) {
            return null;
        }
        return ("Bearer " + token).getBytes(StandardCharsets.UTF_8);
    }
}
