public class Grades {
    public static void main(String[] args) {
        int total = 0;
        int highest = 0;
        int lowest = 101;
        int passed = 0;
        int distinctions = 0;
        int streak = 0;
        int best = 0;

        for (int i = 1; i <= 30; i++) {
            int mark = (i * 17 + 23) % 101;
            total = total + mark;
            if (mark >= 40) {
                passed = passed + 1;
                streak = streak + 1;
            }
            if (mark < 40) {
                streak = 0;
            }
            if (streak > best) {
                best = streak;
            }
            if (mark >= 75) {
                distinctions = distinctions + 1;
            }
            if (mark > highest) {
                highest = mark;
            }
            if (mark < lowest) {
                lowest = mark;
            }
        }

        int average = total / 30;
        int above = 0;
        for (int i = 1; i <= 30; i++) {
            int mark = (i * 17 + 23) % 101;
            if (mark > average) {
                above = above + 1;
            }
        }
        int failed = 30 - passed;
        System.out.println("Total: " + (total));
        System.out.println("Average: " + (average));
        System.out.println("Passed: " + (passed));
        System.out.println("Failed: " + (failed));
        System.out.println("Highest: " + (highest));
        System.out.println("Lowest: " + (lowest));
        System.out.println("Distinctions: " + (distinctions));
        System.out.println("Above average: " + (above));
        System.out.println("Longest streak: " + (best));
    }
}
