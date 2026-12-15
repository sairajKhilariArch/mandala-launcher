package org.mandala.launcher;

import android.accessibilityservice.AccessibilityService;
import android.view.accessibility.AccessibilityEvent;

/**
 * Accessibility service used only to lock the screen on double-tap.
 */
public class MandalaAccessibilityService extends AccessibilityService {
    private static volatile MandalaAccessibilityService instance;

    public static boolean canLock() {
        return instance != null;
    }

    public static boolean lockScreen() {
        MandalaAccessibilityService service = instance;
        if (service == null) {
            return false;
        }
        return service.performGlobalAction(AccessibilityService.GLOBAL_ACTION_LOCK_SCREEN);
    }

    @Override
    protected void onServiceConnected() {
        super.onServiceConnected();
        instance = this;
    }

    @Override
    public void onAccessibilityEvent(AccessibilityEvent event) {
    }

    @Override
    public void onInterrupt() {
    }

    @Override
    public void onDestroy() {
        if (instance == this) {
            instance = null;
        }
        super.onDestroy();
    }
}
